use std::collections::{HashMap, HashSet};

use rustc_hir::BodyId;
use rustc_middle::ty::{Instance, InstanceKind, TyCtxt, TyKind, TypingEnv};

use super::{
    HirId, ItemKind, Mod, OwnerId, Ty,
    pat::PatKind,
    visit::{Visit, visit_body, visit_expr, visit_item_kind, visit_pat},
};
use crate::{
    HirInto,
    hir::{
        DefId, DefKind,
        item::ImplItemKind,
        ty::AdtDef,
        visit::{visit_anon_const, visit_closure, visit_const_arg, visit_impl_item_kind},
    },
};

pub fn extract_extra_info(
    m: &Mod,
    tcx: TyCtxt,
) -> (
    HashMap<HirId, Ty>,
    HashMap<DefId, AdtDef>,
    HashMap<HirId, (DefKind, Option<DefId>)>,
) {
    let mut c = Collector::new(tcx);
    c.visit_mod(m);
    (c.ty_map, c.adt_map, c.res_ids)
}

struct Collector<'tcx> {
    ty_map: HashMap<HirId, Ty>,
    adt_map: HashMap<DefId, AdtDef>,
    body_ids: Vec<BodyId>,
    tcx: TyCtxt<'tcx>,
    hir_ids: HashSet<HirId>,
    res_ids: HashMap<HirId, (DefKind, Option<DefId>)>,
}

impl<'tcx> Collector<'tcx> {
    fn new(tcx: TyCtxt<'tcx>) -> Self {
        Self {
            tcx,
            ty_map: Default::default(),
            adt_map: Default::default(),
            hir_ids: Default::default(),
            body_ids: Vec::with_capacity(2),
            res_ids: Default::default(),
        }
    }

    fn push_body_id(&mut self, id: BodyId) {
        self.body_ids.push(id);
    }

    /// Add every ADT in `ty`, including nested ones and the
    /// `Self` type of any impl an `FnDef` belongs to.
    fn collect_adts(&mut self, ty: rustc_middle::ty::Ty<'tcx>) {
        for arg in ty.walk() {
            let Some(t) = arg.as_type() else { continue };
            match t.kind() {
                TyKind::Adt(..) => self.insert_adt(t),
                TyKind::FnDef(did, _) => self.collect_impl_self(*did),
                _ => {}
            }
        }
    }

    /// If `did` is an associated item of an impl, add the impl's self type.
    fn collect_impl_self(&mut self, did: rustc_span::def_id::DefId) {
        let Some(parent) = self.tcx.opt_parent(did) else {
            return;
        };
        if matches!(
            self.tcx.def_kind(parent),
            rustc_hir::def::DefKind::Impl { .. }
        ) {
            let self_ty = self.tcx.type_of(parent).instantiate_identity();
            self.collect_adts(self_ty);
        }
    }

    fn insert_adt(&mut self, t: rustc_middle::ty::Ty<'tcx>) {
        let TyKind::Adt(adt, _) = t.kind() else {
            return;
        };
        let did: DefId = (&adt.did()).into();
        if self.adt_map.contains_key(&did) {
            return;
        }
        if let Ty::Adt { def, .. } = (&t).hir_into(self.tcx) {
            self.adt_map.insert(did, def);
        }
    }
}

impl<'a, 'tcx> Visit<'a> for Collector<'tcx> {
    fn visit_item_kind(&mut self, t: &'a super::ItemKind) {
        match t {
            ItemKind::Fn { body_id, .. } => {
                self.push_body_id(*body_id);
            }
            ItemKind::Const { body_id, .. } => self.push_body_id(*body_id),
            _ => (),
        }
        visit_item_kind(self, t)
    }

    fn visit_impl_item_kind(&mut self, t: &'a ImplItemKind) {
        match t {
            ImplItemKind::Fn { body_id, .. } => {
                self.push_body_id(*body_id);
            }
            _ => {}
        }
        visit_impl_item_kind(self, t);
    }

    fn visit_anon_const(&mut self, t: &'a super::AnonConst) {
        self.push_body_id(t.body_id);
        visit_anon_const(self, t);
    }

    fn visit_body(&mut self, body: &'a super::Body) {
        let Some(id) = self.body_ids.pop() else {
            panic!("Encountered body {body:?} but no id was set");
        };

        visit_body(self, body);

        let owner: OwnerId = id.hir_id.owner.into();
        let res = self.tcx.typeck_body(id);

        for (lid, def_res) in res.type_dependent_defs().items_in_stable_order() {
            if let Ok((kind, did)) = def_res {
                let args = self.tcx.erase_regions(res.node_args(rustc_hir::HirId {
                    owner: id.hir_id.owner,
                    local_id: lid,
                }));
                let ty_env = TypingEnv::post_analysis(self.tcx, id.hir_id.owner);

                let hir_id = HirId {
                    owner: owner.clone(),
                    local_id: lid.into(),
                };

                let inst = match Instance::try_resolve(self.tcx, ty_env, *did, args) {
                    Ok(Some(inst)) => match inst.def {
                        InstanceKind::Item(def_id) => Some(def_id), // impl method or default
                        // method
                        _ => None, // Virtual (dyn), shims, etc.
                    },
                    _ => None, // unresolvable (generic Self) or error
                };
                self.res_ids
                    .insert(hir_id.into(), (kind.into(), inst.map(|d| (&d).into())));
            }
        }

        for (lid, ty) in res.node_types().items_in_stable_order() {
            let hir_id = HirId {
                owner: owner.clone(),
                local_id: lid.into(),
            };
            if !self.hir_ids.remove(&hir_id) {
                continue;
            }
            self.collect_adts(*ty);
            let ty: Ty = ty.hir_into(self.tcx);
            self.ty_map.insert(hir_id, ty);
        }
    }

    fn visit_expr(&mut self, t: &'a super::expr::Expr) {
        self.hir_ids.insert(t.hir_id.clone());
        visit_expr(self, t);
    }

    fn visit_pat(&mut self, t: &'a super::pat::Pat) {
        match t.kind.as_ref() {
            PatKind::Binding { hir_id, .. } => {
                self.hir_ids.insert(hir_id.clone());
            }
            _ => {}
        }

        visit_pat(self, t);
    }

    fn visit_closure(&mut self, t: &'a super::expr::Closure) {
        self.push_body_id(t.body_id);
        visit_closure(self, t);
    }

    fn visit_const_arg(&mut self, t: &'a super::ConstArg) {
        self.hir_ids.insert(t.hir_id.clone());
        visit_const_arg(self, t);
    }
}
