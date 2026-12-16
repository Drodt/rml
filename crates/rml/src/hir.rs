use std::collections::HashMap;

use expr::*;
use item::*;
use pat::*;
use serde::Serialize;
use stmt::*;
use ty::*;

pub mod conversion;
pub mod expr;
pub mod item;
pub mod pat;
pub mod stmt;
pub mod ty;
pub mod type_extract;
pub mod visit;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Crate {
    pub top_mod: Mod,
    pub types: Vec<HirIdTypeMapping>,
    pub adts: Vec<DefIdAdtMapping>,
    pub field_types: Vec<FieldTypes>,
    pub resolutions: Vec<ResolutionMapping>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ResolutionMapping {
    hir_id: HirId,
    def_kind: DefKind,
    def_id: Option<DefId>,
}

impl From<(HirId, (DefKind, Option<DefId>))> for ResolutionMapping {
    fn from(value: (HirId, (DefKind, Option<DefId>))) -> Self {
        Self {
            hir_id: value.0,
            def_kind: value.1.0,
            def_id: value.1.1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HirIdTypeMapping {
    pub hir_id: HirId,
    pub ty: Ty,
}

impl From<(HirId, Ty)> for HirIdTypeMapping {
    fn from(value: (HirId, Ty)) -> Self {
        Self {
            hir_id: value.0,
            ty: value.1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DefIdAdtMapping {
    pub def_id: DefId,
    pub def: AdtDef,
}

/// The resolved types of all fields of one specific struct, enum, or union
/// type, e.g., `Vec<u8>`. Associated types and constants are replaced by their
/// values where possible, and all lifetimes are erased.
///
/// We only store these for types in [`Crate::types`] that do not depend on
/// generic parameters. We do not follow the fields to further types.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FieldTypes {
    /// Always a [`Ty::Adt`].
    pub ty: Ty,
    pub variants: HashMap<VariantIdx, HashMap<FieldIdx, Ty>>,
}

impl From<(DefId, AdtDef)> for DefIdAdtMapping {
    fn from(value: (DefId, AdtDef)) -> Self {
        Self {
            def_id: value.0,
            def: value.1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Symbol(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct BytePos(pub u32);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SyntaxContext(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Hash)]
pub struct LocalDefId {
    pub local_def_index: DefIndex,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Hash)]
pub struct DefIndex(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Span {
    pub lo: BytePos,
    pub hi: BytePos,
    // pub ctxt: SyntaxContext,
    pub parent: Option<LocalDefId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ident {
    pub name: Symbol,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Hash)]
pub struct OwnerId {
    pub def_id: LocalDefId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HirTy {
    pub hir_id: HirId,
    pub kind: Box<HirTyKind>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Generics {
    pub params: Vec<GenericParam>,
    pub predicates: Vec<WherePredicate>,
    pub has_where_clause_predicates: bool,
    pub where_clause_span: Span,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WherePredicate {
    pub hir_id: HirId,
    pub span: Span,
    pub kind: WherePredicateKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum WherePredicateKind {
    Bound(WhereBoundPredicate),
    Region(WhereRegionPredicate),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WhereBoundPredicate {
    pub origin: PredicateOrigin,
    pub bound_generic_params: Vec<GenericParam>,
    pub bounded_ty: HirTy,
    pub bounds: GenericBounds,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum PredicateOrigin {
    WhereClause,
    GenericParam,
    ImplTrait,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WhereRegionPredicate {
    pub in_where_clause: bool,
    pub lifetime: Lifetime,
    pub bounds: GenericBounds,
}

pub type GenericBounds = Vec<GenericBound>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum Defaultness {
    Default { has_value: bool },
    Final,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ImplItemId {
    pub owner_id: OwnerId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ItemId {
    pub owner_id: OwnerId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Path<R = Res> {
    pub span: Span,
    pub res: R,
    pub segments: Vec<PathSegment>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Def {
    pub kind: DefKind,
    pub id: DefId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum Res<Id = HirId> {
    Def {
        def: Def,
    },
    PrimTy {
        ty: PrimHirTy,
    },
    SelfTyParam {
        trait_: DefId,
    },
    SelfTyAlias {
        alias_to: DefId,
        is_trait_impl: bool,
    },
    SelfCtor {
        def_id: DefId,
    },
    Local {
        id: Id,
    },
    ToolMod,
    OpenMod {
        name: Symbol,
    },
    NonMacroAttr {
        kind: NonMacroAttrKind,
    },
    Err,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Hash)]
pub struct HirId {
    pub owner: OwnerId,
    pub local_id: ItemLocalId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Hash)]
pub struct ItemLocalId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Hash)]
pub struct DefId {
    pub index: DefIndex,
    pub krate: CrateNum,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Hash)]
pub struct CrateNum(pub u32);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
/// the second field is true iff it is a function ctor
pub struct Ctor {
    pub of: CtorOf,
    pub is_fn_ctor: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum DefKind {
    Mod,
    Struct,
    Union,
    Enum,
    Variant,
    Trait,
    TyAlias,
    ForeignTy,
    TraitAlias,
    AssocTy,
    TyParam,
    Fn,
    Const,
    ConstParam,
    Static {
        safety: bool,
        mutability: bool,
        nested: bool,
    },
    Ctor {
        ctor: Ctor,
    },
    AssocFn,
    AssocConst,
    Macro {
        kinds: MacroKinds,
    },
    ExternCrate,
    Use,
    ForeignMod,
    AnonConst,
    OpaqueTy,
    Field,
    LifetimeParam,
    GlobalAsm,
    Impl {
        of_trait: bool,
    },
    Closure,
    SyntheticCoroutineBody,
    TestBinderConstraints,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum NonMacroAttrKind {
    Builtin { name: Symbol },
    Tool,
    DeriveHelper,
    DeriveHelperCompat,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum PrimHirTy {
    Int { ty: IntTy },
    Uint { ty: UintTy },
    Float { ty: FloatTy },
    Str,
    Bool,
    Char,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum IntTy {
    Isize,
    I8,
    I16,
    I32,
    I64,
    I128,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum UintTy {
    Usize,
    U8,
    U16,
    U32,
    U64,
    U128,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum FloatTy {
    F16,
    F32,
    F64,
    F128,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum CtorOf {
    Struct,
    Variant,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
/// The ways in which a macro can be used. A single macro may support several.
pub struct MacroKinds {
    /// A bang macro `foo!()`.
    pub bang: bool,
    /// An attribute macro `#[foo]`.
    pub attr: bool,
    /// A derive macro `#[derive(Foo)]`
    pub derive: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PathSegment {
    pub ident: Ident,
    pub hir_id: HirId,
    pub res: Res,
    pub args: Option<GenericArgs>,
    pub infer_args: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GenericArgs {
    pub args: Vec<GenericArg>,
    pub constraints: Vec<AssocItemConstraint>,
    pub parenthesized: GenericArgsParentheses,
    pub span_ext: Span,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum GenericArg {
    Lifetime { lifetime: Lifetime },
    Type { ty: HirTy },
    Const { c: ConstArg },
    Infer { infer: InferArg },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InferArg {
    pub hir_id: HirId,
    pub span: Span,
    pub kind: InferArgKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum InferArgKind {
    TypeOrConst,
    Const,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum GenericArgsParentheses {
    No,
    ReturnTypeNotation,
    ParenSugar,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AssocItemConstraint {
    pub hir_id: HirId,
    pub ident: Ident,
    pub gen_args: GenericArgs,
    pub kind: AssocItemConstraintKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum AssocItemConstraintKind {
    Equality { term: Term },
    Bound { bounds: Vec<GenericBound> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum GenericBound {
    Trait {
        trait_ref: PolyTraitRef,
    },
    Outlives {
        lifetime: Lifetime,
    },
    Use {
        args: Vec<PreciseCapturingArg>,
        span: Span,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PolyTraitRef {
    pub bound_generic_params: Vec<GenericParam>,
    pub modifiers: TraitBoundModifiers,
    pub trait_ref: TraitRef,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TraitBoundModifiers {
    pub constness: BoundConstness,
    pub polarity: BoundPolarity,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum BoundConstness {
    /// `Type: Trait`
    Never,
    /// `Type: const Trait`
    Always { span: Span },
    /// `Type: [const] Trait`
    Maybe { span: Span },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum BoundPolarity {
    /// `Type: Trait`
    Positive,
    /// `Type: !Trait`
    Negative { span: Span },
    /// `Type: ?Trait`
    Maybe { span: Span },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GenericParam {
    pub hir_id: HirId,
    pub def_id: LocalDefId,
    pub name: ParamName,
    pub span: Span,
    pub pure_wrt_drop: bool,
    pub kind: GenericParamKind,
    pub colon_span: Option<Span>,
    pub source: GenericParamSource,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum GenericParamSource {
    Generics,
    Binder,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum ParamName {
    Plain { ident: Ident },
    Fresh,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum GenericParamKind {
    Lifetime {
        kind: LifetimeParamKind,
    },
    Type {
        default: Option<HirTy>,
        synthetic: bool,
    },
    Const {
        ty: HirTy,
        default: Option<ConstArg>,
        /// The position of the function argument that supplies this parameter,
        /// if any.
        arg_pos: Option<u16>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum LifetimeParamKind {
    Explicit,
    Elided { kind: MissingLifetimeKind },
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum MissingLifetimeKind {
    Underscore,
    Ampersand,
    Comma,
    Brackets,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TraitRef {
    pub path: Path,
    pub hir_ref_id: HirId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum PreciseCapturingArg {
    Lifetime { lifetime: Lifetime },
    Param { arg: PreciseCapturingNonLifetimeArg },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Lifetime {
    pub hir_id: HirId,
    pub ident: Ident,
    pub kind: LifetimeKind,
    pub source: LifetimeSource,
    pub syntax: LifetimeSyntax,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PreciseCapturingNonLifetimeArg {
    pub hir_id: HirId,
    pub ident: Ident,
    pub res: Res,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum LifetimeKind {
    Param { id: LocalDefId },
    ImplicitObjectLifetimeDefault,
    Error,
    Infer,
    Static,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum LifetimeSource {
    Reference,
    Path { angle_brackets: AngleBrackets },
    OutlivesBound,
    PreciseCapturing,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum AngleBrackets {
    Missing,
    Empty,
    Full,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum LifetimeSyntax {
    Implicit,
    ExplicitAnonymous,
    ExplicitBound,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum Term {
    Ty { ty: HirTy },
    Const { c: ConstArg },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConstArg {
    pub hir_id: HirId,
    pub kind: ConstArgKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum ConstArgKind {
    Tup {
        args: Vec<ConstArg>,
    },
    Path {
        path: QPath,
    },
    Anon {
        ac: AnonConst,
    },
    /// Construction of a struct or struct variant.
    Struct {
        path: QPath,
        fields: Vec<ConstArgExprField>,
    },
    /// Call of a tuple constructor.
    TupleCall {
        path: QPath,
        args: Vec<ConstArg>,
    },
    Array {
        array: ConstArgArrayExpr,
    },
    Error,
    Infer,
    Literal {
        lit: LitKind,
        negated: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConstArgExprField {
    pub hir_id: HirId,
    pub span: Span,
    pub field: Ident,
    pub expr: ConstArg,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConstArgArrayExpr {
    pub span: Span,
    pub elems: Vec<ConstArg>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AnonConst {
    pub hir_id: HirId,
    pub def_id: LocalDefId,
    pub body: Body,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum QPath {
    Resolved { ty: Option<HirTy>, path: Path },
    TypeRelative { ty: HirTy, seg: PathSegment },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Spanned<T> {
    pub node: T,
    pub span: Span,
}
