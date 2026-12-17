use rustc_hir::BodyId;

use super::*;
use crate::spec::SpecCase;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Item {
    pub owner_id: OwnerId,
    pub kind: ItemKind,
    pub span: Span,
    pub vis_span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum ItemKind {
    ExternCrate {
        symbol: Option<Symbol>,
        ident: Ident,
    },
    Use {
        tree: UseTree,
    },
    Static {
        ident: Ident,
        ty: HirTy,
        r#mut: bool,
        body: Body,
    },
    Const {
        ty: HirTy,
        ident: Ident,
        generics: Generics,
        rhs: ConstItemRhs,
    },
    Fn {
        ident: Ident,
        sig: FnSig,
        generics: Generics,
        body: Body,
        /// Whether the function actually has a body. If not, `body` is made up
        /// by the compiler.
        has_body: bool,
        /// All cases of the specification.
        spec_cases: Vec<SpecCase>,
        ty_generics: Option<TyGenerics>,
    },
    // Macro(MacroDef, MacroKind),
    Mod {
        ident: Ident,
        r#mod: Mod,
    },
    // GlobalAsm(InlineAsm),
    TyAlias {
        ident: Ident,
        ty: HirTy,
        generics: Generics,
    },
    // OpaqueTy(OpaqueTy),
    Enum {
        ident: Ident,
        def: EnumDef,
        generics: Generics,
    },
    Struct {
        ident: Ident,
        data: VariantData,
        generics: Generics,
    },
    Union {
        ident: Ident,
        data: VariantData,
        generics: Generics,
    },
    Trait {
        constness: bool,
        is_auto: bool,
        safety: bool,
        ident: Ident,
        generics: Generics,
        bounds: GenericBounds,
        items: Vec<TraitItem>,
    },
    TraitAlias {
        constness: bool,
        ident: Ident,
        generics: Generics,
        bounds: GenericBounds,
    },
    Impl {
        r#impl: Impl,
    },
    Macro {
        ident: Ident,
        def: MacroDef,
        kinds: MacroKinds,
    },
    ForeignMod {
        abi: String,
        items: Vec<ForeignItem>,
    },
    GlobalAsm,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MacroDef {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Body {
    #[serde(skip)]
    pub id: BodyId,
    pub params: Vec<Param>,
    pub value: Expr,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
/// The right-hand side of a constant.
pub enum ConstItemRhs {
    Body { body: Body },
    Direct { arg: ConstArg },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Param {
    pub hir_id: HirId,
    pub pat: Pat,
    pub ty_span: Span,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FnSig {
    pub header: FnHeader,
    pub decl: FnDecl,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FnHeader {
    pub safety: bool,
    pub constness: bool,
    pub asyncness: bool,
    pub abi: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Mod {
    pub spans: ModSpans,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ModSpans {
    pub inner_span: Span,
    pub inject_use_span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EnumDef {
    pub variants: Vec<Variant>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Variant {
    pub ident: Ident,
    pub hir_id: HirId,
    pub def_id: LocalDefId,
    pub data: VariantData,
    pub disr_expr: Option<AnonConst>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum VariantData {
    Struct {
        fields: Vec<FieldDef>,
        recovered: bool,
    },
    Tuple {
        def: Vec<FieldDef>,
        hir_id: HirId,
        local_def_id: LocalDefId,
    },
    Unit {
        hir_id: HirId,
        local_def_id: LocalDefId,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FieldDef {
    pub span: Span,
    pub vis_span: Span,
    pub ident: Ident,
    pub hir_id: HirId,
    pub def_id: LocalDefId,
    pub ty: HirTy,
    pub safety: bool,
    pub default: Option<AnonConst>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TraitItem {
    pub ident: Ident,
    pub owner_id: OwnerId,
    pub generics: Generics,
    pub kind: TraitItemKind,
    pub span: Span,
    pub defaultness: Defaultness,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum TraitItemKind {
    Const {
        ty: HirTy,
        rhs: Option<ConstItemRhs>,
    },
    Fn {
        sig: FnSig,
        trait_fn: TraitFn,
        /// All cases of the specification.
        spec_cases: Vec<SpecCase>,
        ty_generics: Option<TyGenerics>,
    },
    Type {
        bounds: GenericBounds,
        ty: Option<HirTy>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum TraitFn {
    /// No default body in the trait, just a signature.
    Required { params: Vec<Param> },
    /// Both signature and body are provided in the trait.
    Provided { body: Body },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ForeignItem {
    pub ident: Ident,
    pub kind: ForeignItemKind,
    pub owner_id: OwnerId,
    pub span: Span,
    pub vis_span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum ForeignItemKind {
    Fn {
        sig: FnSig,
        params: Vec<Param>,
        generics: Generics,
        ty_generics: Option<TyGenerics>,
    },
    Static {
        ty: HirTy,
        r#mut: bool,
        safety: bool,
    },
    Type,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Impl {
    pub constness: bool,
    pub generics: Generics,
    pub of_trait: Option<TraitImplHeader>,
    pub self_ty: HirTy,
    pub items: Vec<ImplItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TraitImplHeader {
    pub safety: bool,
    pub polarity: ImplPolarity,
    pub defaultness: Defaultness,
    pub defaultness_span: Option<Span>,
    pub trait_ref: TraitRef,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum ImplPolarity {
    Positive,
    Negative { span: Span },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ImplItem {
    pub ident: Ident,
    pub owner_id: OwnerId,
    pub generics: Generics,
    pub kind: ImplItemKind,
    pub impl_kind: ImplItemImplKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum ImplItemImplKind {
    Inherent {
        vis_span: Span,
    },
    Trait {
        defaultness: Defaultness,
        /// Item in the trait that this item implements.
        trait_item_def_id: Option<DefId>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum ImplItemKind {
    Const {
        ty: HirTy,
        rhs: ConstItemRhs,
    },
    Fn {
        sig: FnSig,
        body: Body,
        /// All cases of the specification.
        spec_cases: Vec<SpecCase>,
        ty_generics: Option<TyGenerics>,
    },
    Type {
        ty: HirTy,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum HirTyKind {
    Slice {
        ty: HirTy,
    },
    Array {
        ty: HirTy,
        len: ConstArg,
    },
    Ptr {
        ty: HirTy,
        r#mut: bool,
    },
    Ref {
        lifetime: Lifetime,
        ty: HirTy,
        r#mut: bool,
    },
    FnPtr {
        ty: FnPtrHirTy,
    },
    Never,
    Tup {
        tys: Vec<HirTy>,
    },
    Path {
        path: QPath,
    },
    /// An opaque type, i.e., `impl Trait`.
    OpaqueDef {
        ty: OpaqueTy,
    },
    TraitObject {
        refs: Vec<PolyTraitRef>,
        lifetime: Lifetime,
        syntax: TraitObjectSyntax,
    },
    Infer,
    Err,
    Pat {
        ty: HirTy,
        pat: TyPat,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OpaqueTy {
    pub hir_id: HirId,
    pub def_id: LocalDefId,
    pub bounds: GenericBounds,
    pub origin: OpaqueTyOrigin,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum OpaqueTyOrigin {
    /// `-> impl Trait`
    FnReturn {
        /// The defining function.
        parent: LocalDefId,
        in_trait_or_impl: Option<RpitContext>,
    },
    /// `async fn`
    AsyncFn {
        /// The defining function.
        parent: LocalDefId,
        in_trait_or_impl: Option<RpitContext>,
    },
    /// `type Foo = impl Trait;`
    TyAlias {
        /// The type alias or associated type.
        parent: LocalDefId,
        in_assoc_ty: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum RpitContext {
    Trait,
    TraitImpl,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TyPat {
    pub hir_id: HirId,
    pub kind: TyPatKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum TyPatKind {
    Range { start: ConstArg, end: ConstArg },
    NotNull,
    Or { pats: Vec<TyPat> },
    Err,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum TraitObjectSyntax {
    Dyn,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FnPtrHirTy {
    pub safety: bool,
    pub abi: String,
    pub generic_params: Vec<GenericParam>,
    pub decl: FnDecl,
    pub param_idents: Vec<Option<Ident>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FnDecl {
    pub inputs: Vec<HirTy>,
    pub output: FnRetTy,
    pub c_variadic: bool,
    pub implicit_self: ImplicitSelfKind,
    pub lifetime_elision_allowed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum FnRetTy {
    DefaultReturn { span: Span },
    Return { ty: HirTy },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum ImplicitSelfKind {
    Imm,
    Mut,
    RefImm,
    RefMut,
    None,
}

pub type UsePath = Path<PerNS>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
/// The resolutions of a path in each namespace.
pub struct PerNS {
    pub value_ns: Option<Res>,
    pub type_ns: Option<Res>,
    pub macro_ns: Option<Res>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UseTree {
    pub prefix: UsePath,
    pub kind: UseKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum UseKind {
    Single { ident: Ident },
    Glob,
    Nested { items: Vec<NestedUseTree> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NestedUseTree {
    pub tree: UseTree,
    pub hir_id: HirId,
    pub def_id: LocalDefId,
}
