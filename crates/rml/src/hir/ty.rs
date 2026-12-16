use std::{collections::HashMap, num::NonZero};

use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum Ty {
    Bool,
    Char,
    Int {
        ty: IntTy,
    },
    Uint {
        ty: UintTy,
    },
    Float {
        ty: FloatTy,
    },
    /// A struct, enum, or union. Its definition is in [`Crate::adts`].
    ///
    /// [`Crate::adts`]: crate::hir::Crate::adts
    Adt {
        def_id: DefId,
        args: Vec<GenericTyArgKind>,
    },
    Foreign {
        def_id: DefId,
    },
    Str,
    Array {
        ty: Box<Ty>,
        len: Box<Const>,
    },
    Pat {
        ty: Box<Ty>,
        pat: Box<Pattern>,
    },
    Slice {
        ty: Box<Ty>,
    },
    RawPtr {
        ty: Box<Ty>,
        r#mut: bool,
    },
    Ref {
        region: Region,
        ty: Box<Ty>,
        r#mut: bool,
    },
    FnDef {
        def_id: DefId,
        args: Binder<Vec<GenericTyArgKind>>,
    },
    FnPtr {
        binder: Binder<FnSigTys>,
        header: FnHeader,
    },
    Dynamic {
        binders: Vec<Binder<ExistentialPredicate>>,
        region: Region,
    },
    Closure {
        def_id: DefId,
        args: Vec<GenericTyArgKind>,
    },
    CoroutineClosure {
        // def_id: DefId,
        // args: Vec<GenericTyArgKind>,
    },
    Coroutine {
        //  def_id: DefId,
        // args: Vec<GenericTyArgKind>,
    },
    CoroutineWitness {
        //  def_id: DefId,
        // args: Vec<GenericTyArgKind>,
    },
    Never,
    Tuple {
        tys: Vec<Ty>,
    },
    Alias {
        is_rigid: bool,
        ty: AliasTy,
    },
    Param {
        ty: ParamTy,
    },
    Bound {
        idx: BoundVarIndexKind,
        ty: BoundTy,
    },
    Placeholder {
        placeholder: Placeholder<BoundTy>,
    },
    Infer {
        // infer: InferTy,
    },
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AdtDef {
    pub did: DefId,
    pub variants: HashMap<VariantIdx, VariantDef>,
    pub flags: AdtFlags,
    // pub repr: ReprOptions,
    pub kind: AdtKind,
    pub path_str: String,
    pub foreign_generics: Option<TyGenerics>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AdtFlags(pub u16);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum AdtKind {
    Struct,
    Union,
    Enum,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Hash)]
pub struct VariantIdx(pub u32);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VariantDef {
    pub def_id: DefId,
    pub ctor: Option<VariantCtor>,
    pub name: Symbol,
    pub discr: VariantDiscr,
    pub fields: HashMap<FieldIdx, TyFieldDef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VariantCtor {
    pub kind: CtorKind,
    pub id: DefId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Hash)]
pub struct FieldIdx(pub u32);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TyFieldDef {
    pub did: DefId,
    pub name: Symbol,
    /// The type as declared, i.e., without inserting any generic arguments.
    pub ty: Ty,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum CtorKind {
    Fn,
    Const,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum VariantDiscr {
    Explicit { def_id: DefId },
    Relative { idx: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum Const {
    Param {
        pc: ParamConst,
    },
    Infer, //(InferConst),
    Bound {
        idx: BoundVarIndexKind,
        bound_var: BoundVar,
    },
    Placeholder, //(Placeholder<BoundVar>),
    Alias {
        is_rigid: bool,
        ac: AliasConst,
    },
    Value {
        value: Value,
    },
    Error,
    Expr {
        expr: ConstExpr,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Value {
    pub ty: Ty,
    pub valtree: ValTree,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ParamConst {
    pub index: u32,
    pub name: Symbol,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum InferConst {
    Var { id: ConstVid },
    Fresh { idx: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConstVid(pub u32);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConstExpr {
    pub kind: ConstExprKind,
    pub args: Vec<GenericTyArgKind>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum ConstExprKind {
    Binop { kind: BinOpKind },
    UnOp { op: UnOp },
    FunctionCall,
    Cast { kind: CastKind },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum CastKind {
    As,
    Use,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BoundVar(pub u32);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AliasConst {
    pub kind: AliasConstKind,
    pub args: Vec<GenericTyArgKind>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum AliasConstKind {
    Projection { def_id: DefId },
    InherentSelf { def_id: DefId },
    InherentImpl { def_id: DefId },
    Free { def_id: DefId },
    Anon { def_id: DefId },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum ValTree {
    Leaf { scalar_int: ScalarInt },
    Branch { branches: Vec<Const> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScalarInt {
    pub data: u128,
    pub size: NonZero<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum Pattern {
    Range { start: Const, end: Const },
    Or { pats: Vec<Pattern> },
    NotNull,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Binder<T> {
    pub value: T,
    pub bound_vars: Vec<BoundVarKind>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum BoundVarKind {
    Ty { kind: BoundTyKind },
    Region { region: BoundRegionKind },
    Const,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum BoundTyKind {
    Anon,
    Param { def_id: DefId },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum BoundRegionKind {
    Anon,
    NamedForPrinting { name: Symbol },
    Named { def_id: DefId },
    ClosureEnv,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FnSigTys {
    pub inputs_and_output: Vec<Ty>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum ExistentialPredicate {
    Trait { pred: ExistentialTraitRef },
    Projection { pred: ExistentialProjection },
    AutoTrait { def_id: DefId },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExistentialTraitRef {
    pub def_id: DefId,
    pub args: Vec<GenericTyArgKind>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExistentialProjection {
    pub def_id: DefId,
    pub args: Vec<GenericTyArgKind>,
    pub term: TyTerm,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum TyTerm {
    Ty { ty: Ty },
    Const { c: Const },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum AliasTyKind {
    Projection { def_id: DefId },
    Inherent { def_id: DefId },
    Opaque { def_id: DefId },
    Free { def_id: DefId },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AliasTy {
    pub kind: AliasTyKind,
    pub args: Vec<GenericTyArgKind>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum GenericTyArgKind {
    Lifetime { region: Region },
    Type { ty: Ty },
    Const { r#const: Const },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum Region {
    EarlyParam {
        param: EarlyParamRegion,
    },
    Bound {
        idx: BoundVarIndexKind,
        region: BoundRegion,
    },
    LateParam {
        param: LateParamRegion,
    },
    Static,
    Var, //(RegionVid)
    Placeholder {
        placeholder: Placeholder<BoundRegion>,
    },
    /// The compiler erases the lifetimes of all types inside of bodies.
    Erased,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EarlyParamRegion {
    pub index: u32,
    pub name: Symbol,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BoundRegion {
    pub var: BoundVar,
    pub kind: BoundRegionKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LateParamRegion {
    pub scope: DefId,
    pub kind: LateParamRegionKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum LateParamRegionKind {
    Anon { index: u32 },
    NamedAnon { index: u32, name: Symbol },
    Named { def_id: DefId },
    ClosureEnv,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ParamTy {
    pub index: u32,
    pub name: Symbol,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum BoundVarIndexKind {
    Bound { idx: DebruijnIndex },
    Canonical,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DebruijnIndex(pub u32);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BoundTy {
    pub var: BoundVar,
    pub kind: BoundTyKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Placeholder<T> {
    pub universe: UniverseIndex,
    pub bound: T,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UniverseIndex(pub u32);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum InferTy {
    TyVar { id: TyVid },
    IntVar { id: IntVid },
    FloatVar { id: FloatVid },
    FreshTy { id: u32 },
    FreshIntTy { id: u32 },
    FreshFloatTy { id: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TyVid(pub u32);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IntVid(pub u32);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FloatVid(pub u32);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TyGenerics {
    pub parent: Option<DefId>,
    pub parent_count: usize,
    pub params: Vec<TyGenericParamDef>,
    pub has_self: bool,
    pub has_self_bound_regions: Option<Span>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TyGenericParamDef {
    pub name: Symbol,
    pub def_id: DefId,
    pub index: u32,
    pub pure_wrt_drop: bool,
    pub kind: TyGenericParamDefKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "serde_tag")]
pub enum TyGenericParamDefKind {
    Lifetime,
    Type {
        has_default: bool,
        synthetic: bool,
    },
    Const {
        has_default: bool,
        arg_pos: Option<u16>,
    },
}
