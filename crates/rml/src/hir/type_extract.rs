use std::collections::{HashMap, HashSet};

use rustc_middle::ty::{Instance, InstanceKind, TyCtxt, TyKind, TypingEnv};

use super::{
    HirId, Mod, OwnerId, Ty,
    pat::PatKind,
    visit::{Visit, visit_body, visit_expr, visit_pat},
};
use crate::{
    HirInto,
    hir::{DefId, DefKind, conversion::convert_adt_def, ty::AdtDef, visit::visit_const_arg},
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
            res_ids: Default::default(),
        }
    }

    /// Add every ADT in `ty`, including nested ones, the ones in the fields of
    /// other ADTs, and the `Self` type of any impl an `FnDef` belongs to.
    /// Hence, `adt_map` contains every ADT that any converted type refers to.
    fn collect_adts(&mut self, ty: rustc_middle::ty::Ty<'tcx>) {
        let mut todo = vec![ty];
        while let Some(ty) = todo.pop() {
            for arg in ty.walk() {
                let Some(t) = arg.as_type() else { continue };
                match t.kind() {
                    TyKind::Adt(adt, _) => self.insert_adt(adt, &mut todo),
                    TyKind::FnDef(did, _) => todo.extend(self.impl_self_ty(did)),
                    _ => {}
                }
            }
        }
    }

    /// If `did` is an associated item of an impl, get the impl's self type.
    fn impl_self_ty(&self, did: rustc_span::def_id::DefId) -> Option<rustc_middle::ty::Ty<'tcx>> {
        let parent = self.tcx.opt_parent(did)?;
        matches!(
            self.tcx.def_kind(parent),
            rustc_hir::def::DefKind::Impl { .. }
        )
        .then(|| self.declared_ty(parent))
    }

    /// Add `adt` and push the types of its fields to `todo`, unless we already
    /// know `adt`.
    fn insert_adt(
        &mut self,
        adt: rustc_middle::ty::AdtDef<'tcx>,
        todo: &mut Vec<rustc_middle::ty::Ty<'tcx>>,
    ) {
        let did: DefId = (&adt.did()).into();
        if self.adt_map.contains_key(&did) {
            return;
        }
        self.adt_map.insert(did, convert_adt_def(&adt, self.tcx));
        todo.extend(adt.all_fields().map(|f| self.declared_ty(f.did)));
    }

    /// The type of `did` without inserting any generic arguments.
    fn declared_ty(&self, did: rustc_span::def_id::DefId) -> rustc_middle::ty::Ty<'tcx> {
        self.tcx
            .type_of(did)
            .instantiate_identity()
            .skip_normalization()
    }
}

impl<'a, 'tcx> Visit<'a> for Collector<'tcx> {
    fn visit_body(&mut self, body: &'a super::Body) {
        visit_body(self, body);

        let id = body.id;
        let owner: OwnerId = id.hir_id.owner.into();
        let res = self.tcx.typeck_body(id);

        for (lid, def_res) in res.type_dependent_defs().items_in_stable_order() {
            if let Ok((kind, did)) = def_res {
                let args = self
                    .tcx
                    .erase_and_anonymize_regions(res.node_args(rustc_hir::HirId {
                        owner: id.hir_id.owner,
                        local_id: lid,
                    }));
                let ty_env = TypingEnv::post_analysis_no_rigid_aliases(self.tcx, id.hir_id.owner);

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

    fn visit_const_arg(&mut self, t: &'a super::ConstArg) {
        self.hir_ids.insert(t.hir_id.clone());
        visit_const_arg(self, t);
    }
}
