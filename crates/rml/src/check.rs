use crate::ctx::RmlCtxt;

pub(crate) mod purity;

impl<'tcx> RmlCtxt<'tcx> {
    pub fn validate(&mut self) {
        // TODO: Const arguments (e.g., `P<2>`) and defaults of const parameters
        // (e.g., `const M: usize = 2`) are body owners, too, but fail in
        // `check_purity`: rustc has not lowered them yet, so they have no THIR
        // body.
        for did in self.tcx.hir_body_owners() {
            self.check_purity(did);
        }
    }
}
