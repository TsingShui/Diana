//! Builds a passive Java hook plan from original DEX declarations.

use std::collections::HashSet;
use std::sync::Arc;

use diana_decomp::p0::{ClassFacts, Fact, MethodDeclaration, MethodDirectoryEntry};
use diana_decomp::{ClassKey, RequestError};
use serde::Serialize;

use super::at;
use super::decompile::{self, DecompileError};
use super::images::ImageSet;
use super::request::RequestScope;
use super::selector::{ClassSelector, MethodSelector, SelectorError};

#[derive(Debug, thiserror::Error)]
pub(crate) enum HookError {
    #[error(transparent)]
    Selector(#[from] SelectorError),
    #[error(transparent)]
    Decompile(#[from] DecompileError),
    #[error(transparent)]
    Request(#[from] RequestError),
    #[error("{0}")]
    Unsupported(String),
}

impl HookError {
    pub fn code(&self) -> u8 {
        match self {
            Self::Selector(error) => error.code(),
            Self::Decompile(error) => error.code(),
            _ => 1,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HookPlan {
    class_name: String,
    methods: Vec<HookMethod>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HookMethod {
    at: String,
    signature: String,
    name: String,
    parameter_types: Vec<String>,
    is_static: bool,
}

pub(crate) struct Candidate {
    pub at: String,
    pub kind: &'static str,
    pub signature: String,
    pub reason: Option<&'static str>,
}

pub(crate) struct Candidates {
    pub methods: Vec<Candidate>,
    pub issue: Option<String>,
}

struct OriginalClass {
    entry: Option<usize>,
    logical: u32,
    class_def: u32,
    facts: Arc<ClassFacts>,
}

impl OriginalClass {
    fn read(scope: &RequestScope, selector: &ClassSelector) -> Result<Self, HookError> {
        let (images, selection) = ImageSet::resolve(scope, selector, super::image_jobs())?;
        let selected = images.selection(&selection);
        let engine = decompile::focus_engine(&images, selected.image)?;
        let facts = engine.class_facts(ClassKey {
            dex: selected.image.dex,
            class_def: selected.class_def,
        })?;
        Ok(Self {
            entry: selected.image.entry.map(|entry| entry.0),
            logical: selected.image.logical.0,
            class_def: selected.class_def.0,
            facts,
        })
    }

    fn matches(&self, selector: &ClassSelector) -> bool {
        let descriptor = selector.descriptor.is_empty()
            || selector.descriptor == self.facts.descriptor().units();
        match (selector.entry, selector.logical, selector.class_def) {
            (None, None, None) => descriptor,
            (Some(entry), Some(logical), Some(class_def)) => {
                descriptor
                    && usize::try_from(entry).ok() == Some(self.entry.unwrap_or(0))
                    && logical == self.logical
                    && class_def == self.class_def
            }
            _ => false,
        }
    }

    fn locator(&self, method: &MethodDirectoryEntry) -> String {
        at::method_index(self.entry, self.logical, self.class_def, method.method().0)
    }

    fn signature(&self, declaration: &MethodDeclaration) -> String {
        format!(
            "{}->{}{}",
            at::escape_units(self.facts.descriptor().units()),
            at::escape_units(declaration.name_units()),
            at::escape_units(declaration.prototype_units()),
        )
    }
}

type ArgumentKey<'a> = (&'a [u16], &'a [u16]);

fn argument_key(declaration: &MethodDeclaration) -> ArgumentKey<'_> {
    let prototype = declaration.prototype_units();
    let arguments = prototype
        .strip_suffix(declaration.return_type.units())
        .unwrap_or(prototype);
    (declaration.name_units(), arguments)
}

fn argument_collisions(facts: &ClassFacts) -> Result<HashSet<ArgumentKey<'_>>, RequestError> {
    let mut seen = HashSet::new();
    let mut collisions = HashSet::new();
    seen.try_reserve(facts.methods().len())
        .map_err(|_| RequestError::PlatformCapacity)?;
    for method in facts.methods() {
        if let Fact::Present(declaration) = method.declaration() {
            let key = argument_key(declaration);
            if !seen.insert(key) && !collisions.contains(&key) {
                collisions
                    .try_reserve(1)
                    .map_err(|_| RequestError::PlatformCapacity)?;
                collisions.insert(key);
            }
        }
    }
    Ok(collisions)
}

fn unsupported(
    method: &MethodDirectoryEntry,
    declaration: &MethodDeclaration,
    collisions: &HashSet<ArgumentKey<'_>>,
) -> Option<&'static str> {
    let flags = method.access_flags();
    let name = declaration.name_units();
    if flags.is_constructor() || name.first() == Some(&u16::from(b'<')) {
        Some("constructor or class initializer")
    } else if flags.is_native() {
        Some("native method")
    } else if flags.is_abstract() {
        Some("abstract method")
    } else if flags.is_bridge() {
        Some("bridge method")
    } else if method.code_offset().is_none() {
        Some("method has no DEX body")
    } else if name.first() == Some(&u16::from(b'$'))
        || name.iter().copied().eq("class".encode_utf16())
    {
        Some("name reserved by the Frida Java bridge")
    } else if collisions.contains(&argument_key(declaration)) {
        Some("multiple declarations have the same name and parameters")
    } else {
        None
    }
}

pub(crate) fn candidates(
    scope: &RequestScope,
    selector: &ClassSelector,
) -> Result<Candidates, HookError> {
    let class = OriginalClass::read(scope, selector)?;
    let collisions = argument_collisions(&class.facts)?;
    let mut methods = Vec::new();
    methods
        .try_reserve(class.facts.methods().len())
        .map_err(|_| RequestError::PlatformCapacity)?;
    let mut issue = class.facts.methods_issue().map(ToString::to_string);
    for method in class.facts.methods() {
        let flags = method.access_flags();
        let kind = if flags.is_static() {
            "static"
        } else {
            "instance"
        };
        let (signature, reason) = match method.declaration() {
            Fact::Present(declaration) => (
                class.signature(declaration),
                unsupported(method, declaration, &collisions),
            ),
            _ => {
                issue.get_or_insert_with(|| {
                    "one or more method declarations are unavailable".into()
                });
                (String::new(), Some("declaration unavailable"))
            }
        };
        methods.push(Candidate {
            at: class.locator(method),
            kind,
            signature,
            reason,
        });
    }
    Ok(Candidates { methods, issue })
}

pub(crate) fn plan(
    scope: &RequestScope,
    selectors: &[MethodSelector],
) -> Result<HookPlan, HookError> {
    // A named selector must establish its uniqueness across the input even
    // when the other selectors use coordinates from a specific DEX.
    let anchor = selectors
        .iter()
        .find(|selector| selector.class.entry.is_none())
        .or_else(|| selectors.first())
        .ok_or(SelectorError::Syntax("select at least one method"))?;
    let class = OriginalClass::read(scope, &anchor.class)?;
    if !selectors
        .iter()
        .all(|selector| class.matches(&selector.class))
    {
        return Err(SelectorError::Syntax("select methods from one original class").into());
    }
    let descriptor = utf16(class.facts.descriptor().units(), "class descriptor")?;
    let class_name = object_name(&descriptor)
        .ok_or_else(|| HookError::Unsupported("invalid Java class descriptor".into()))?;
    let collisions = argument_collisions(&class.facts)?;
    let mut methods = Vec::new();
    let mut seen = HashSet::new();
    methods
        .try_reserve(selectors.len())
        .map_err(|_| RequestError::PlatformCapacity)?;
    seen.try_reserve(selectors.len())
        .map_err(|_| RequestError::PlatformCapacity)?;
    for selector in selectors {
        let id = decompile::select_method(&class.facts, selector)?;
        if !seen.insert(id) {
            continue;
        }
        let entry = class
            .facts
            .methods()
            .iter()
            .find(|entry| entry.method() == id)
            .ok_or(SelectorError::InvalidIndex)?;
        let Fact::Present(declaration) = entry.declaration() else {
            return Err(SelectorError::InvalidIndex.into());
        };
        let signature = class.signature(declaration);
        if let Some(reason) = unsupported(entry, declaration, &collisions) {
            return Err(HookError::Unsupported(format!("{signature}: {reason}")));
        }
        let name = utf16(declaration.name_units(), "method name")?;
        let parameter_types = declaration
            .parameter_types
            .iter()
            .map(|parameter| parameter_type(parameter.units()))
            .collect::<Result<_, _>>()?;
        methods.push(HookMethod {
            at: class.locator(entry),
            signature,
            name,
            parameter_types,
            is_static: entry.access_flags().is_static(),
        });
    }
    Ok(HookPlan {
        class_name,
        methods,
    })
}

fn utf16(units: &[u16], label: &str) -> Result<String, HookError> {
    String::from_utf16(units)
        .map_err(|_| HookError::Unsupported(format!("{label} is not valid UTF-16")))
}

fn object_name(descriptor: &str) -> Option<String> {
    let name = descriptor.strip_prefix('L')?.strip_suffix(';')?;
    (!name.is_empty()).then(|| name.replace('/', "."))
}

fn parameter_type(units: &[u16]) -> Result<String, HookError> {
    let descriptor = utf16(units, "parameter type")?;
    let element = descriptor.trim_start_matches('[');
    let binding = match element {
        "Z" => Some("boolean".to_owned()),
        "B" => Some("byte".to_owned()),
        "S" => Some("short".to_owned()),
        "C" => Some("char".to_owned()),
        "I" => Some("int".to_owned()),
        "J" => Some("long".to_owned()),
        "F" => Some("float".to_owned()),
        "D" => Some("double".to_owned()),
        _ => object_name(element),
    };
    let binding = binding.ok_or_else(|| {
        HookError::Unsupported(format!("unsupported parameter type {descriptor}"))
    })?;
    Ok(if descriptor.starts_with('[') {
        descriptor.replace('/', ".")
    } else {
        binding
    })
}
