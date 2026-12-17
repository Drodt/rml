use paste::paste;

use super::*;

macro_rules! create_visitor_traits {
    ($($name:ident : $ty:ty), *) => {
        /// Syntax tree traversal to walk a shared borrow of a [Term] syntax tree.
        pub trait Visit<'ast> {
            $(
                paste!{
                    fn [< visit_ $name >] (&mut self, t: &'ast $ty) {
                        [< visit_ $name >](self, t)
                    }
                }
            )*
        }

        $(
            impl Visitable for $ty {
                fn visit<'ast, V: Visit<'ast>>(&'ast self, v: &mut V) {
                    paste!{
                        v.[< visit_ $name >](self)
                    }
                }
            }
        )*
    };
}

/// Conveniance trait for traversal of a shared borrow of a syntax tree.
pub trait Visitable {
    fn visit<'ast, V: Visit<'ast>>(&'ast self, v: &mut V);
}

// Only necessary fns for collecting types rn.
create_visitor_traits! {
  mod: Mod,
  item: Item,
  item_kind: ItemKind,
  body: Body,
  impl: Impl,
  expr: Expr,
  const_block: ConstBlock,
  let_expr: LetExpr,
  block: Block,
  arm: Arm,
  closure: Closure,
  expr_field: ExprField,
  stmt: Stmt,
  let_stmt: LetStmt,
  param: Param,
  pat: Pat,
  pat_expr: PatExpr,
  const_arg: ConstArg,
  anon_const: AnonConst,
  hir_ty: HirTy,
  ty_pat: TyPat,
  fn_ptr_hir_ty: FnPtrHirTy,
  fn_decl: FnDecl,
  impl_item: ImplItem,
  impl_item_kind: ImplItemKind,
  trait_item: TraitItem,
  trait_item_kind: TraitItemKind,
  foreign_item: ForeignItem,
  const_item_rhs: ConstItemRhs,
  variant_data: VariantData,
  generics: Generics,
  generic_param: GenericParam,
  generic_bound: GenericBound,
  poly_trait_ref: PolyTraitRef,
  generic_args: GenericArgs,
  path_segment: PathSegment,
  path: Path,
  qpath: QPath
}

pub fn visit_mod<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a Mod) {
    for i in &x.items {
        v.visit_item(i);
    }
}

pub fn visit_item<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a Item) {
    v.visit_item_kind(&x.kind);
}

pub fn visit_item_kind<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a ItemKind) {
    match x {
        ItemKind::ExternCrate {
            symbol: _,
            ident: _,
        } => {}
        ItemKind::Use { .. } => {}
        ItemKind::Static { ty, body, .. } => {
            v.visit_hir_ty(ty);
            v.visit_body(body);
        }
        ItemKind::Const {
            ty, generics, rhs, ..
        } => {
            v.visit_generics(generics);
            v.visit_hir_ty(ty);
            v.visit_const_item_rhs(rhs);
        }
        ItemKind::Fn {
            body,
            sig,
            generics,
            ..
        } => {
            v.visit_generics(generics);
            v.visit_fn_decl(&sig.decl);
            v.visit_body(body);
        }
        ItemKind::Mod { r#mod: m, .. } => v.visit_mod(m),
        ItemKind::TyAlias { ty, generics, .. } => {
            v.visit_generics(generics);
            v.visit_hir_ty(ty);
        }
        ItemKind::Enum { def, generics, .. } => {
            v.visit_generics(generics);
            for variant in &def.variants {
                v.visit_variant_data(&variant.data);
                if let Some(c) = &variant.disr_expr {
                    v.visit_anon_const(c);
                }
            }
        }
        ItemKind::Struct { data, generics, .. } | ItemKind::Union { data, generics, .. } => {
            v.visit_generics(generics);
            v.visit_variant_data(data);
        }
        ItemKind::Trait {
            generics,
            bounds,
            items,
            ..
        } => {
            v.visit_generics(generics);
            for b in bounds {
                v.visit_generic_bound(b);
            }
            for i in items {
                v.visit_trait_item(i);
            }
        }
        ItemKind::TraitAlias {
            generics, bounds, ..
        } => {
            v.visit_generics(generics);
            for b in bounds {
                v.visit_generic_bound(b);
            }
        }
        ItemKind::Impl { r#impl: i } => v.visit_impl(i),
        ItemKind::Macro { .. } => {}
        ItemKind::ForeignMod { items, .. } => {
            for i in items {
                v.visit_foreign_item(i);
            }
        }
        ItemKind::GlobalAsm => {}
    }
}

pub fn visit_body<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a Body) {
    for p in &x.params {
        v.visit_param(p);
    }
    v.visit_expr(&x.value);
}

pub fn visit_param<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a Param) {
    v.visit_pat(&x.pat);
}

pub fn visit_pat<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a Pat) {
    match x.kind.as_ref() {
        PatKind::Wild => {}
        PatKind::Binding { pat, .. } => {
            if let Some(p) = pat {
                v.visit_pat(p);
            }
        }
        PatKind::Struct { path, fields, .. } => {
            v.visit_qpath(path);
            for f in fields {
                v.visit_pat(&f.pat);
            }
        }
        PatKind::TupleStruct { path, pats, .. } => {
            v.visit_qpath(path);
            for p in pats {
                v.visit_pat(p);
            }
        }
        PatKind::Or { pats } => {
            for p in pats {
                v.visit_pat(p);
            }
        }
        PatKind::Never => {}
        PatKind::Tuple { pats, .. } => {
            for p in pats {
                v.visit_pat(p);
            }
        }
        PatKind::Deref { pat } => v.visit_pat(pat),
        PatKind::Ref { pat, .. } => v.visit_pat(pat),
        PatKind::Range { lhs, rhs, .. } => {
            if let Some(e) = lhs {
                v.visit_pat_expr(e);
            }
            if let Some(e) = rhs {
                v.visit_pat_expr(e);
            }
        }
        PatKind::Slice { start, mid, rest } => {
            for p in start {
                v.visit_pat(p);
            }
            if let Some(p) = mid {
                v.visit_pat(p);
            }
            for p in rest {
                v.visit_pat(p);
            }
        }
        PatKind::Err => {}
        PatKind::Missing => {}
        PatKind::Expr { expr } => v.visit_pat_expr(expr),
        PatKind::Guard { pat, guard } => {
            v.visit_pat(pat);
            v.visit_expr(guard);
        }
    }
}

pub fn visit_impl<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a Impl) {
    v.visit_generics(&x.generics);
    if let Some(t) = &x.of_trait {
        v.visit_path(&t.trait_ref.path);
    }
    v.visit_hir_ty(&x.self_ty);
    for i in &x.items {
        v.visit_impl_item(i);
    }
}

pub fn visit_expr<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a Expr) {
    match x.kind.as_ref() {
        ExprKind::ConstBlock { block } => v.visit_const_block(block),
        ExprKind::Array { exprs } => {
            for e in exprs {
                v.visit_expr(e);
            }
        }
        ExprKind::Call { callee, args } => {
            v.visit_expr(callee);
            for e in args {
                v.visit_expr(e);
            }
        }
        ExprKind::MethodCall {
            segment,
            callee,
            args,
            ..
        } => {
            v.visit_path_segment(segment);
            v.visit_expr(callee);
            for e in args {
                v.visit_expr(e);
            }
        }
        ExprKind::Tup { exprs } => {
            for e in exprs {
                v.visit_expr(e);
            }
        }
        ExprKind::Binary { left, right, .. } => {
            v.visit_expr(left);
            v.visit_expr(right);
        }
        ExprKind::Unary { expr, .. } => {
            v.visit_expr(expr);
        }
        ExprKind::Lit { .. } => {}
        ExprKind::Cast { expr, ty } => {
            v.visit_expr(expr);
            v.visit_hir_ty(ty);
        }
        ExprKind::Type { expr, ty } => {
            v.visit_expr(expr);
            v.visit_hir_ty(ty);
        }
        ExprKind::DropTemps { expr } => {
            v.visit_expr(expr);
        }
        ExprKind::Let { r#let } => {
            v.visit_let_expr(r#let);
        }
        ExprKind::If { cond, then, els } => {
            v.visit_expr(cond);
            v.visit_expr(then);
            if let Some(e) = els {
                v.visit_expr(e);
            }
        }
        ExprKind::Loop { block, .. } => {
            v.visit_block(block);
        }
        ExprKind::Match { expr, arms, .. } => {
            v.visit_expr(expr);
            for a in arms {
                v.visit_arm(a);
            }
        }
        ExprKind::Closure { closure } => v.visit_closure(closure),
        ExprKind::Block { block, .. } => {
            v.visit_block(block);
        }
        ExprKind::GhostBlock { block } => {
            v.visit_block(block);
        }
        ExprKind::Snapshot { expr, .. } => {
            v.visit_expr(expr);
        }
        ExprKind::Assign { left, right, .. } => {
            v.visit_expr(left);
            v.visit_expr(right);
        }
        ExprKind::AssignOp { left, right, .. } => {
            v.visit_expr(left);
            v.visit_expr(right);
        }
        ExprKind::Field { expr, .. } => {
            v.visit_expr(expr);
        }
        ExprKind::Index { base, idx, .. } => {
            v.visit_expr(base);
            v.visit_expr(idx);
        }
        ExprKind::Path { path } => v.visit_qpath(path),
        ExprKind::AddrOf { expr, .. } => {
            v.visit_expr(expr);
        }
        ExprKind::Break { expr, .. } => {
            if let Some(e) = expr {
                v.visit_expr(e);
            }
        }
        ExprKind::Continue { .. } => {}
        ExprKind::Ret { expr } => {
            if let Some(e) = expr {
                v.visit_expr(e);
            }
        }
        ExprKind::Become { expr } => v.visit_expr(expr),
        ExprKind::InlineAsm => {}
        ExprKind::OffsetOf { ty, .. } => v.visit_hir_ty(ty),
        ExprKind::Struct {
            path,
            fields,
            tail: rest,
        } => {
            v.visit_qpath(path);
            for f in fields {
                v.visit_expr_field(f);
            }
            if let StructTailExpr::Base { base } = rest {
                v.visit_expr(base);
            }
        }
        ExprKind::Repeat { expr, len } => {
            v.visit_expr(expr);
            v.visit_const_arg(len);
        }
        ExprKind::Yield { expr, .. } => {
            v.visit_expr(expr);
        }
        ExprKind::Err => {}
        ExprKind::Use { expr, .. } => v.visit_expr(expr),
    }
}

pub fn visit_const_block<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a ConstBlock) {
    v.visit_body(&x.body);
}

pub fn visit_let_expr<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a LetExpr) {
    v.visit_pat(&x.pat);
    if let Some(ty) = &x.ty {
        v.visit_hir_ty(ty);
    }
    v.visit_expr(&x.init);
}

pub fn visit_block<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a Block) {
    for s in &x.stmts {
        v.visit_stmt(s);
    }
    if let Some(e) = &x.expr {
        v.visit_expr(e);
    }
}

pub fn visit_arm<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a Arm) {
    v.visit_pat(&x.pat);
    if let Some(e) = &x.guard {
        v.visit_expr(e);
    }
    v.visit_expr(&x.body);
}

pub fn visit_closure<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a Closure) {
    for p in &x.bound_generic_params {
        v.visit_generic_param(p);
    }
    v.visit_fn_decl(&x.fn_decl);
    v.visit_body(&x.body);
}

pub fn visit_expr_field<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a ExprField) {
    v.visit_expr(&x.expr);
}

pub fn visit_stmt<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a Stmt) {
    match &x.kind {
        StmtKind::Let { r#let } => v.visit_let_stmt(r#let),
        StmtKind::Item { item } => v.visit_item(item),
        StmtKind::Expr { expr } => v.visit_expr(expr),
        StmtKind::Semi { expr } => v.visit_expr(expr),
    }
}

pub fn visit_let_stmt<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a LetStmt) {
    v.visit_pat(&x.pat);
    if let Some(ty) = &x.ty {
        v.visit_hir_ty(ty);
    }
    if let Some(e) = &x.init {
        v.visit_expr(e);
    }
    if let Some(b) = &x.els {
        v.visit_block(b);
    }
}

pub fn visit_pat_expr<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a PatExpr) {
    match &x.kind {
        PatExprKind::Lit { .. } => {}
        PatExprKind::Path { path } => v.visit_qpath(path),
    }
}

pub fn visit_const_arg<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a ConstArg) {
    match &x.kind {
        ConstArgKind::Tup { args } => {
            for a in args {
                v.visit_const_arg(a);
            }
        }
        ConstArgKind::Path { path } => v.visit_qpath(path),
        ConstArgKind::Anon { ac } => v.visit_anon_const(ac),
        ConstArgKind::Struct { path, fields } => {
            v.visit_qpath(path);
            for f in fields {
                v.visit_const_arg(&f.expr);
            }
        }
        ConstArgKind::TupleCall { path, args } => {
            v.visit_qpath(path);
            for a in args {
                v.visit_const_arg(a);
            }
        }
        ConstArgKind::Array { array } => {
            for a in &array.elems {
                v.visit_const_arg(a);
            }
        }
        ConstArgKind::Error => {}
        ConstArgKind::Infer => {}
        ConstArgKind::Literal { .. } => {}
    }
}

pub fn visit_anon_const<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a AnonConst) {
    v.visit_body(&x.body);
}

pub fn visit_hir_ty<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a HirTy) {
    match &*x.kind {
        HirTyKind::Slice { ty } => v.visit_hir_ty(ty),
        HirTyKind::Array { ty, len } => {
            v.visit_hir_ty(ty);
            v.visit_const_arg(len);
        }
        HirTyKind::Ptr { ty, .. } => v.visit_hir_ty(ty),
        HirTyKind::Ref { ty, .. } => v.visit_hir_ty(ty),
        HirTyKind::FnPtr { ty } => v.visit_fn_ptr_hir_ty(ty),
        HirTyKind::Never => {}
        HirTyKind::Tup { tys } => {
            for ty in tys {
                v.visit_hir_ty(ty);
            }
        }
        HirTyKind::Path { path } => v.visit_qpath(path),
        HirTyKind::OpaqueDef { ty } => {
            for b in &ty.bounds {
                v.visit_generic_bound(b);
            }
        }
        HirTyKind::TraitObject { refs, .. } => {
            for r in refs {
                v.visit_poly_trait_ref(r);
            }
        }
        HirTyKind::Infer => {}
        HirTyKind::Err => {}
        HirTyKind::Pat { ty, pat } => {
            v.visit_hir_ty(ty);
            v.visit_ty_pat(pat);
        }
    };
}

pub fn visit_ty_pat<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a TyPat) {
    match &x.kind {
        TyPatKind::Range { start, end } => {
            v.visit_const_arg(start);
            v.visit_const_arg(end);
        }
        TyPatKind::NotNull => {}
        TyPatKind::Or { pats } => {
            for p in pats {
                v.visit_ty_pat(p);
            }
        }
        TyPatKind::Err => {}
    }
}

pub fn visit_fn_ptr_hir_ty<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a FnPtrHirTy) {
    for p in &x.generic_params {
        v.visit_generic_param(p);
    }
    v.visit_fn_decl(&x.decl);
}

pub fn visit_fn_decl<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a FnDecl) {
    for ty in &x.inputs {
        v.visit_hir_ty(ty);
    }

    if let FnRetTy::Return { ty } = &x.output {
        v.visit_hir_ty(ty);
    }
}

pub fn visit_impl_item<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a ImplItem) {
    v.visit_generics(&x.generics);
    v.visit_impl_item_kind(&x.kind);
}

pub fn visit_impl_item_kind<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a ImplItemKind) {
    match x {
        ImplItemKind::Const { ty, rhs } => {
            v.visit_hir_ty(ty);
            v.visit_const_item_rhs(rhs);
        }
        ImplItemKind::Fn { sig, body, .. } => {
            v.visit_fn_decl(&sig.decl);
            v.visit_body(body);
        }
        ImplItemKind::Type { ty } => {
            v.visit_hir_ty(ty);
        }
    }
}

pub fn visit_trait_item<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a TraitItem) {
    v.visit_generics(&x.generics);
    v.visit_trait_item_kind(&x.kind);
}

pub fn visit_trait_item_kind<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a TraitItemKind) {
    match x {
        TraitItemKind::Const { ty, rhs } => {
            v.visit_hir_ty(ty);
            if let Some(rhs) = rhs {
                v.visit_const_item_rhs(rhs);
            }
        }
        TraitItemKind::Fn { sig, trait_fn, .. } => {
            v.visit_fn_decl(&sig.decl);
            match trait_fn {
                // Without a body, there is nothing to find types for.
                TraitFn::Required { .. } => {}
                TraitFn::Provided { body } => v.visit_body(body),
            }
        }
        TraitItemKind::Type { bounds, ty } => {
            for b in bounds {
                v.visit_generic_bound(b);
            }
            if let Some(ty) = ty {
                v.visit_hir_ty(ty);
            }
        }
    }
}

pub fn visit_foreign_item<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a ForeignItem) {
    match &x.kind {
        ForeignItemKind::Fn { sig, generics, .. } => {
            v.visit_generics(generics);
            v.visit_fn_decl(&sig.decl);
        }
        ForeignItemKind::Static { ty, .. } => v.visit_hir_ty(ty),
        ForeignItemKind::Type => {}
    }
}

pub fn visit_const_item_rhs<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a ConstItemRhs) {
    match x {
        ConstItemRhs::Body { body } => v.visit_body(body),
        ConstItemRhs::Direct { arg } => v.visit_const_arg(arg),
    }
}

pub fn visit_variant_data<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a VariantData) {
    let fields = match x {
        VariantData::Struct { fields, .. } => fields,
        VariantData::Tuple { def, .. } => def,
        VariantData::Unit { .. } => return,
    };
    for f in fields {
        v.visit_hir_ty(&f.ty);
        if let Some(c) = &f.default {
            v.visit_anon_const(c);
        }
    }
}

pub fn visit_generics<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a Generics) {
    for p in &x.params {
        v.visit_generic_param(p);
    }
    for p in &x.predicates {
        let bounds = match &p.kind {
            WherePredicateKind::Bound(b) => {
                for p in &b.bound_generic_params {
                    v.visit_generic_param(p);
                }
                v.visit_hir_ty(&b.bounded_ty);
                &b.bounds
            }
            WherePredicateKind::Region(r) => &r.bounds,
        };
        for b in bounds {
            v.visit_generic_bound(b);
        }
    }
}

pub fn visit_generic_param<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a GenericParam) {
    match &x.kind {
        GenericParamKind::Lifetime { .. } => {}
        GenericParamKind::Type { default, .. } => {
            if let Some(ty) = default {
                v.visit_hir_ty(ty);
            }
        }
        GenericParamKind::Const { ty, default, .. } => {
            v.visit_hir_ty(ty);
            if let Some(c) = default {
                v.visit_const_arg(c);
            }
        }
    }
}

pub fn visit_generic_bound<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a GenericBound) {
    match x {
        GenericBound::Trait { trait_ref } => v.visit_poly_trait_ref(trait_ref),
        GenericBound::Outlives { .. } => {}
        GenericBound::Use { .. } => {}
    }
}

pub fn visit_poly_trait_ref<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a PolyTraitRef) {
    for p in &x.bound_generic_params {
        v.visit_generic_param(p);
    }
    v.visit_path(&x.trait_ref.path);
}

pub fn visit_generic_args<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a GenericArgs) {
    for a in &x.args {
        match a {
            GenericArg::Lifetime { .. } => {}
            GenericArg::Type { ty } => v.visit_hir_ty(ty),
            GenericArg::Const { c } => v.visit_const_arg(c),
            GenericArg::Infer { .. } => {}
        }
    }
    for c in &x.constraints {
        v.visit_generic_args(&c.gen_args);
        match &c.kind {
            AssocItemConstraintKind::Equality {
                term: Term::Ty { ty },
            } => v.visit_hir_ty(ty),
            AssocItemConstraintKind::Equality {
                term: Term::Const { c },
            } => v.visit_const_arg(c),
            AssocItemConstraintKind::Bound { bounds } => {
                for b in bounds {
                    v.visit_generic_bound(b);
                }
            }
        }
    }
}

pub fn visit_path_segment<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a PathSegment) {
    if let Some(args) = &x.args {
        v.visit_generic_args(args);
    }
}

pub fn visit_path<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a Path) {
    for s in &x.segments {
        v.visit_path_segment(s);
    }
}

pub fn visit_qpath<'a, V: Visit<'a> + ?Sized>(v: &mut V, x: &'a QPath) {
    match x {
        QPath::Resolved { ty, path } => {
            if let Some(ty) = ty {
                v.visit_hir_ty(ty);
            }
            v.visit_path(path);
        }
        QPath::TypeRelative { ty, seg } => {
            v.visit_hir_ty(ty);
            v.visit_path_segment(seg);
        }
    }
}
