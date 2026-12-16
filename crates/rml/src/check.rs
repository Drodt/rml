use rustc_hir::def::DefKind;
use rustc_middle::ty::{AnonConstKind, TyCtxt};

use crate::ctx::RmlCtxt;

pub(crate) mod purity;

impl<'tcx> RmlCtxt<'tcx> {
    pub fn validate(&mut self) {
        for did in self.tcx.hir_body_owners() {
            self.check_purity(did);
        }
    }
}

/// Type-checks the crate in the same order as rustc.
///
/// rustc only knows the type of a const argument (e.g., in `P<2>`) or of the
/// default of a const parameter after it has checked the surrounding item or
/// body. Hence, this must run before we access the type or body of any
/// constant.
pub(crate) fn check_types(tcx: TyCtxt<'_>) {
    // The result is irrelevant, as we abort on any reported error below.
    let _ = tcx.ensure_result().check_type_wf(());

    let (consts, bodies): (Vec<_>, Vec<_>) = tcx.hir_body_owners().partition(|&did| {
        tcx.def_kind(did) == DefKind::AnonConst
            && tcx.anon_const_kind(did) != AnonConstKind::NonTypeSystemInline
    });
    // Outer constants come before the ones nested in them.
    for did in bodies.into_iter().chain(consts) {
        if !tcx.is_typeck_child(did.to_def_id()) {
            tcx.ensure_ok().typeck(did);
        }
    }

    tcx.dcx().abort_if_errors();
}
