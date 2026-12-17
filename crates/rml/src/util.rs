use rustc_attr_ir::{AttrItem, Attribute};
use rustc_hir::def_id::DefId;
use rustc_middle::ty::TyCtxt;
use rustc_span::Symbol;

pub fn is_attr(attr: &Attribute, str: &str) -> bool {
    match &attr {
        Attribute::Parsed(_) | Attribute::DeriveHelper(_) => false,
        Attribute::Tool { item, .. } => {
            let segments = &item.path.segments;
            segments.len() >= 2 && segments[0].as_str() == "rml" && segments[1].as_str() == str
        }
    }
}

pub fn is_spec_attr(attr: &Attribute, str: &str) -> bool {
    match &attr {
        Attribute::Parsed(_) | Attribute::DeriveHelper(_) => false,
        Attribute::Tool { item, .. } => {
            let segments = &item.path.segments;
            segments.len() >= 3
                && segments[0].as_str() == "rml"
                && segments[1].as_str() == "spec"
                && segments[2].as_str() == str
        }
    }
}

/// All attributes of `def_id`. To look for one exact path, use
/// [`has_tool_attr`] instead.
pub fn all_attrs<'tcx>(tcx: TyCtxt<'tcx>, def_id: DefId) -> &'tcx [Attribute] {
    #[expect(deprecated)]
    tcx.get_all_attrs(def_id)
}

/// Whether `def_id` has a tool attribute with exactly the given `path`.
pub fn has_tool_attr<const N: usize>(tcx: TyCtxt, def_id: DefId, path: [&str; N]) -> bool {
    tcx.tool_attrs(def_id, &path.map(Symbol::intern))
        .next()
        .is_some()
}

pub fn is_logic(tcx: TyCtxt, def_id: DefId) -> bool {
    has_tool_attr(tcx, def_id, ["rml", "decl", "logic"])
}

pub fn is_ghost(tcx: TyCtxt, def_id: DefId) -> bool {
    has_tool_attr(tcx, def_id, ["rml", "decl", "ghost"])
}
pub fn is_snapshot(tcx: TyCtxt, def_id: DefId) -> bool {
    has_tool_attr(tcx, def_id, ["rml", "spec", "snapshot"])
}

pub fn is_internal(tcx: TyCtxt, def_id: DefId) -> bool {
    has_tool_attr(tcx, def_id, ["rml", "decl", "internal"])
}

pub fn is_trusted(tcx: TyCtxt, def_id: DefId) -> bool {
    has_tool_attr(tcx, def_id, ["rml", "decl", "trusted"])
}

pub fn is_spec(tcx: TyCtxt, def_id: DefId) -> bool {
    // `tool_attrs` only finds exact paths, but we accept any `rml::spec::*`.
    get_spec_part(all_attrs(tcx, def_id)).is_some()
}

/// Whether the item has a `#[pure]` attribute. Even if this returns `false`, it
/// might be pure.
pub fn is_declared_pure(tcx: TyCtxt, def_id: DefId) -> bool {
    has_tool_attr(tcx, def_id, ["rml", "decl", "pure"])
}

/// Whether the item has a `#[strictly_pure]` attribute. Even if this returns
/// `false`, it might be strictly pure or pure.
pub fn is_declared_strictly_pure(tcx: TyCtxt, def_id: DefId) -> bool {
    has_tool_attr(tcx, def_id, ["rml", "decl", "strictly_pure"])
}

pub fn get_spec_part<'a>(attrs: &'a [Attribute]) -> Option<(Symbol, &'a AttrItem)> {
    for attr in attrs.iter() {
        let Attribute::Tool { item: attr, .. } = attr else {
            continue;
        };

        if attr.path.segments.len() < 3 {
            continue;
        }

        let segs = &attr.path.segments;

        if segs[0].as_str() == "rml" && segs[1].as_str() == "spec" {
            return Some((segs[2], attr));
        }
    }
    None
}
