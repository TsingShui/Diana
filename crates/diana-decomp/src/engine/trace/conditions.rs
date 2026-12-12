//! Required edges, not a path enumeration. A dominating block alone does
//! not determine which exit was taken. Its child must have a unique entry
//! after excluding edges reachable only through the child itself.
use super::{BlockId, Control, EdgeKind, InsnArg, InsnType, Local, SsaVar, Stop, Walk};

pub(super) const MAX_WORK: usize = 65_536;

#[derive(serde::Serialize)]
pub struct Edge {
    pub from: u32,
    pub to: u32,
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub case: Option<i32>,
}

impl Edge {
    fn new(from: BlockId, to: BlockId, kind: EdgeKind) -> Self {
        let (kind, case) = match kind {
            EdgeKind::Normal => ("normal", None),
            EdgeKind::True => ("true", None),
            EdgeKind::False => ("false", None),
            EdgeKind::Exception => ("exception", None),
            EdgeKind::SwitchCase(key) => ("case", Some(key)),
            EdgeKind::SwitchDefault => ("default", None),
        };
        Self {
            from: from.0,
            to: to.0,
            kind,
            case,
        }
    }
}

impl std::fmt::Display for Edge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "B{} -> B{} {}", self.from, self.to, self.kind)?;
        if let Some(key) = self.case {
            write!(f, " {key}")?;
        }
        Ok(())
    }
}

fn value(arg: &InsnArg) -> String {
    if let Some(var) = arg.as_register().and_then(SsaVar::from_reg) {
        format!("v{}.{}", var.reg_num, var.version)
    } else {
        arg.literal_value()
            .map_or_else(|| "?".into(), |value| value.to_string())
    }
}

impl Walk<'_, '_> {
    pub(super) fn incoming(
        &mut self,
        frame: usize,
        parent: usize,
        from: BlockId,
        to: BlockId,
        kind: EdgeKind,
    ) -> Result<usize, Stop> {
        let edge = Edge::new(from, to, kind);
        let id = self.push(frame, Some(parent), "incoming", edge.to_string(), None)?;
        self.result.nodes[id].edge = Some(edge);
        Ok(id)
    }

    pub(super) fn guards(
        &mut self,
        control: &Control<'_>,
        parent: usize,
        mut block: BlockId,
        local: &mut Local,
    ) -> Result<(), Stop> {
        while let Some(work) = self.condition_work {
            let Some(dom) = control.tree.idom(block) else {
                break;
            };
            if dom == block || dom == BlockId::INVALID {
                break;
            }
            let predecessors = control.body.cfg.predecessors_with_kind(block);
            let Some(left) = work.checked_sub(predecessors.len().saturating_add(1)) else {
                self.condition_work = None;
                self.issue(
                    control.frame,
                    parent,
                    "condition search stopped at 65536 block and edge visits".into(),
                )?;
                break;
            };
            self.condition_work = Some(left);
            let mut entries = predecessors
                .iter()
                .copied()
                .filter(|&(pred, _)| !control.tree.dominates(block, pred));
            if let Some((from, kind)) = entries.next() {
                if from == dom && entries.next().is_none() {
                    self.condition(control, parent, (dom, block, kind), local)?;
                }
            }
            block = dom;
        }
        Ok(())
    }

    pub(super) fn condition(
        &mut self,
        control: &Control<'_>,
        parent: usize,
        key: (BlockId, BlockId, EdgeKind),
        local: &mut Local,
    ) -> Result<(), Stop> {
        let (from, to, kind) = key;
        if kind == EdgeKind::Normal {
            return Ok(());
        }
        let frame = control.frame;
        if let Some(&first) = local.guards.get(&key) {
            let id = self.push(
                frame,
                Some(parent),
                "condition",
                format!("see #{first}"),
                None,
            )?;
            self.result.nodes[id].link = Some(first);
            return Ok(());
        }
        let edge = Edge::new(from, to, kind);
        let (text, pc, operands) = if kind == EdgeKind::Exception {
            // The edge does not pin a throwing instruction or an exception type.
            (edge.to_string(), None, &[][..])
        } else {
            let Some(insn) = control.body.cfg.block(from).and_then(|b| b.terminator()) else {
                return self.issue(frame, parent, format!("missing branch for {edge}"));
            };
            let predicate = match (kind, insn.insn_type, &insn.args[..]) {
                (EdgeKind::True | EdgeKind::False, InsnType::If, [a, b]) => {
                    let Some(op) = insn.payload.if_op else {
                        return self.issue(frame, parent, format!("missing test for {edge}"));
                    };
                    let test = if kind == EdgeKind::True {
                        op
                    } else {
                        op.invert()
                    };
                    format!("{} {test} {}", value(a), value(b))
                }
                (EdgeKind::SwitchCase(_) | EdgeKind::SwitchDefault, InsnType::Switch, [arg]) => {
                    format!("switch {}", value(arg))
                }
                _ => return self.issue(frame, parent, format!("missing test for {edge}")),
            };
            (
                format!("{predicate} ({edge})"),
                Some(insn.offset),
                &insn.args[..],
            )
        };
        let id = self.push(frame, Some(parent), "condition", text, pc)?;
        self.result.nodes[id].edge = Some(edge);
        local.guards.try_reserve(1)?;
        local.guards.insert(key, id);
        for arg in operands {
            self.operand(frame, id, arg, local)?;
        }
        Ok(())
    }
}
