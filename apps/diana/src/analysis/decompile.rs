//! One validated selection to the same Engine execution's owned P9 publication.

use diana_decomp::p0::{ClassFacts, Fact};
use diana_decomp::render::Rendered;
use diana_decomp::{
    ByteOffset, ClassKey, DexImage, Engine, ImageOrigin, InputId, MethodFailure, MethodId, Request,
    RequestError,
};
use serde::Serialize;

use super::images::{ImageError, ImageRef, ImageSet, LogicalDex};
use super::request::RequestScope;
use super::selector::{MethodSelector, Selector, SelectorError};

#[derive(Debug, thiserror::Error)]
pub enum DecompileError {
    #[error(transparent)]
    Selector(#[from] SelectorError),
    #[error(transparent)]
    Image(#[from] ImageError),
    #[error(transparent)]
    Engine(#[from] diana_decomp::input::InputError),
    #[error(transparent)]
    Request(#[from] RequestError),
    #[error("method selection is unresolved ({kind:?}): {detail}")]
    Unresolved {
        kind: diana_decomp::FailureKind,
        detail: String,
    },
}

impl DecompileError {
    pub fn code(&self) -> u8 {
        match self {
            Self::Selector(error) => error.code(),
            _ => 1,
        }
    }
}

/// Maps request-local Engine identities to the original physical/logical input.
#[derive(Debug, Serialize)]
pub struct Selection {
    pub entry: Option<usize>,
    pub logical: LogicalDex,
    #[serde(serialize_with = "byte_offset")]
    pub header_offset: ByteOffset,
    pub class: ClassKey,
    pub method: Option<MethodId>,
    pub class_at: String,
    pub method_at: Option<String>,
}

fn byte_offset<S: serde::Serializer>(
    offset: &ByteOffset,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    offset.0.serialize(serializer)
}

/// Owns the original selection and rendered result.
/// Neither product borrows the input lease or Engine.
#[derive(Serialize)]
pub struct Decompiled {
    pub selection: Selection,
    #[serde(rename = "result")]
    pub rendered: Rendered,
    pub issues: Vec<DecompileIssue>,
}

#[derive(Debug, Serialize)]
pub struct DecompileIssue {
    pub method_id: Option<u32>,
    pub class: String,
    pub name: String,
    pub prototype: String,
    pub stage: String,
    pub reason: String,
}

/// Runs the shared Engine chain with one method worker.
pub fn run(scope: &RequestScope, selector: &Selector) -> Result<Decompiled, DecompileError> {
    run_with_jobs(scope, selector, 1)
}

/// Uses the selected method ID directly, or analyzes every known class member.
/// Method lookup consumes the same Engine's cached P0 directory; it does not
/// read bodies, recreate declarations or analyze siblings of a selected method.
pub fn run_with_jobs(
    scope: &RequestScope,
    selector: &Selector,
    jobs: usize,
) -> Result<Decompiled, DecompileError> {
    run_presentation(scope, selector, jobs)
}

fn run_presentation(
    scope: &RequestScope,
    selector: &Selector,
    jobs: usize,
) -> Result<Decompiled, DecompileError> {
    #[cfg(feature = "perf")]
    let _decompile_timer = crate::analysis::perf::Timer::new(&crate::analysis::perf::DECOMPILE_NS);
    let class_selector = match selector {
        Selector::Class(class) => class,
        Selector::Method(method) => &method.class,
        Selector::Field(_) | Selector::String(_) => {
            return Err(SelectorError::Syntax("this command selects a class or a method").into());
        }
    };
    let (images, selection) = {
        #[cfg(feature = "perf")]
        let _timer = crate::analysis::perf::Timer::new(&crate::analysis::perf::RESOLVE_NS);
        ImageSet::resolve(scope, class_selector, super::image_jobs())?
    };
    let selected = images.selection(&selection);
    let engine = focus_engine(&images, selected.image)?.with_method_jobs(jobs);
    let class = ClassKey {
        dex: selected.image.dex,
        class_def: selected.class_def,
    };
    let entry = selected.image.entry.map(|entry| entry.0);
    let logical = selected.image.logical;
    let class_at = super::at::class(entry, logical.0, class.class_def.0, &selected.descriptor);
    let (method, method_at, rendered, issues) = match selector {
        Selector::Method(selector) => {
            let facts = {
                #[cfg(feature = "perf")]
                let _timer =
                    crate::analysis::perf::Timer::new(&crate::analysis::perf::CLASS_FACTS_NS);
                engine.class_facts(class)?
            };
            let method = {
                #[cfg(feature = "perf")]
                let _timer =
                    crate::analysis::perf::Timer::new(&crate::analysis::perf::METHOD_SELECT_NS);
                select_method(&facts, selector)?
            };
            let method_at = super::at::method(
                entry,
                logical.0,
                class.class_def.0,
                method.0,
                &selected.descriptor,
                &selector.name,
                &selector.prototype,
            );
            let result = {
                #[cfg(feature = "perf")]
                let _timer = crate::analysis::perf::Timer::new(&crate::analysis::perf::ANALYZE_NS);
                engine.analyze_method(class, method)?
            };
            let issues = method_issues(&result.failures, &facts, Some(method));
            (Some(method), Some(method_at), result.rendered, issues)
        }
        Selector::Class(_) => {
            let result = {
                #[cfg(feature = "perf")]
                let _timer = crate::analysis::perf::Timer::new(&crate::analysis::perf::ANALYZE_NS);
                engine.analyze(Request {
                    class,
                    method: None,
                })?
            };
            (
                None,
                None,
                result.rendered,
                method_issues(&result.failures, &result.facts, None),
            )
        }
        Selector::Field(_) | Selector::String(_) => unreachable!("selection checked above"),
    };
    Ok(Decompiled {
        selection: Selection {
            entry,
            logical,
            header_offset: selected.image.header_offset,
            class,
            method,
            class_at,
            method_at,
        },
        rendered,
        issues,
    })
}

pub(super) fn focus_engine<'a>(
    images: &'a ImageSet<'_>,
    image: &ImageRef,
) -> Result<Engine<'a>, DecompileError> {
    // Keep the original DexId when opening only the defining image.
    let defining = DexImage {
        bytes: {
            #[cfg(feature = "perf")]
            let _timer = crate::analysis::perf::Timer::new(&crate::analysis::perf::IMAGE_BYTES_NS);
            images.bytes(image)?
        },
        header_offset: image.header_offset,
        origin: ImageOrigin {
            input: InputId(
                u64::try_from(image.entry.map_or(0, |entry| entry.0))
                    .map_err(|_| RequestError::PlatformCapacity)?,
            ),
        },
    };
    #[cfg(feature = "perf")]
    let _timer = crate::analysis::perf::Timer::new(&crate::analysis::perf::ENGINE_OPEN_NS);
    Ok(Engine::focus(defining, image.dex)?)
}

fn method_issues(
    failures: &[MethodFailure],
    facts: &ClassFacts,
    selected: Option<MethodId>,
) -> Vec<DecompileIssue> {
    failures
        .iter()
        .filter_map(|failure| {
            let method_id = failure
                .class
                .encode_utf16()
                .eq(facts.descriptor().units().iter().copied())
                .then(|| {
                    let mut matching = facts.methods().iter().filter(|entry| {
                        let Fact::Present(declaration) = entry.declaration() else {
                            return false;
                        };
                        failure
                            .name
                            .encode_utf16()
                            .eq(declaration.name_units().iter().copied())
                            && failure
                                .prototype
                                .encode_utf16()
                                .eq(declaration.prototype_units().iter().copied())
                    });
                    let method = matching.next()?.method();
                    matching.next().is_none().then_some(method)
                })
                .flatten();
            if selected.is_some_and(|selected| method_id.is_some_and(|id| id != selected)) {
                return None;
            }
            Some(DecompileIssue {
                method_id: method_id.map(|method| method.0),
                class: failure.class.clone(),
                name: failure.name.clone(),
                prototype: failure.prototype.clone(),
                stage: failure.stage.clone(),
                reason: failure.reason.clone(),
            })
        })
        .collect()
}

pub(super) fn select_method(
    facts: &ClassFacts,
    selector: &MethodSelector,
) -> Result<MethodId, DecompileError> {
    let mut found = None;
    let mut unavailable = facts.methods_issue();
    let mut not_read = false;
    let index_only =
        selector.method.is_some() && selector.name.is_empty() && selector.prototype.is_empty();
    for entry in facts.methods() {
        if let Some(id) = selector.method
            && entry.method().0 != id
        {
            continue;
        }
        match entry.declaration() {
            Fact::Present(declaration) => {
                if !index_only
                    && (declaration.name_units() != selector.name
                        || declaration.prototype_units() != selector.prototype)
                {
                    if selector.method.is_some() {
                        return Err(SelectorError::InvalidIndex.into());
                    }
                    continue;
                }
                if found.replace(entry.method()).is_some() {
                    return Err(SelectorError::Ambiguous.into());
                }
            }
            Fact::Unavailable(error) => {
                unavailable = Some(error);
            }
            Fact::Absent | Fact::NotRead => not_read = true,
        }
    }
    if let Some(method) = found {
        return Ok(method);
    }
    if let Some(error) = unavailable {
        return Err(DecompileError::Unresolved {
            kind: error.kind(),
            detail: error.to_string(),
        });
    }
    if not_read {
        return Err(DecompileError::Unresolved {
            kind: diana_decomp::FailureKind::Unsupported,
            detail: "original method declaration was not delivered".to_owned(),
        });
    }
    Err(if selector.method.is_some() {
        SelectorError::InvalidIndex
    } else {
        SelectorError::NotFound
    }
    .into())
}
