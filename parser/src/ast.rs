#[derive(Debug)]
pub enum AstNode {
    Program(Vec<AstNode>),

    // ===== 赋值 =====
    Assign {
        target: Box<AstNode>,
        value: Box<AstNode>,
    },
    AugAssign {
        target: Box<AstNode>,
        op: String,
        value: Box<AstNode>,
    },
    MultiAssign {
        targets: Vec<AstNode>,
        values: Vec<AstNode>,
    },
    /// 变量注解：x: int / x: int = 1
    AnnAssign {
        target: Box<AstNode>,
        annotation: Box<AstNode>,
        value: Option<Box<AstNode>>,
    },

    // ===== 表达式 =====
    Call {
        func: Box<AstNode>,
        args: Vec<AstNode>,
    },
    /// 关键字参数 name=value
    KeywordArg {
        name: String,
        value: Box<AstNode>,
    },
    /// 参数展开 *args
    StarredArg(Box<AstNode>),
    /// 关键字参数展开 **kwargs
    DoubleStarredArg(Box<AstNode>),
    Identifier(String),
    Integer(String),
    Float(String),
    Complex(String),
    Ellipsis,
    String(String),
    Bool(bool),
    None,
    BinaryOp {
        left: Box<AstNode>,
        op: String,
        right: Box<AstNode>,
    },
    Compare {
        left: Box<AstNode>,
        ops: Vec<String>,
        comparators: Vec<AstNode>,
    },
    UnaryOp {
        op: String,
        expr: Box<AstNode>,
    },
    Conditional {
        cond: Box<AstNode>,
        body: Box<AstNode>,
        orelse: Box<AstNode>,
    },
    /// 海象运算符 target := value
    NamedExpr {
        target: Box<AstNode>,
        value: Box<AstNode>,
    },
    Lambda {
        params: Vec<Parameter>,
        body: Box<AstNode>,
    },
    Paren(Box<AstNode>),
    Yield(Option<Box<AstNode>>),
    YieldFrom(Box<AstNode>),
    Await(Box<AstNode>),

    // ===== 字面量容器 =====
    List(Vec<AstNode>),
    Set(Vec<AstNode>),
    Dict(Vec<DictItem>),
    Tuple(Vec<AstNode>),
    ListComp {
        expr: Box<AstNode>,
        generators: Vec<Comprehension>,
    },
    SetComp {
        expr: Box<AstNode>,
        generators: Vec<Comprehension>,
    },
    DictComp {
        key: Box<AstNode>,
        value: Box<AstNode>,
        generators: Vec<Comprehension>,
    },
    GeneratorComp {
        expr: Box<AstNode>,
        generators: Vec<Comprehension>,
    },

    // ===== 下标与属性 =====
    Index {
        value: Box<AstNode>,
        index: Box<AstNode>,
    },
    Slice {
        value: Box<AstNode>,
        start: Option<Box<AstNode>>,
        end: Option<Box<AstNode>>,
        step: Option<Box<AstNode>>,
    },
    Attribute {
        value: Box<AstNode>,
        attr: String,
    },

    // ===== 语句 =====
    ExprStmt(Box<AstNode>),
    If {
        cond: Box<AstNode>,
        body: Vec<AstNode>,
        orelse: Vec<AstNode>,
    },
    While {
        cond: Box<AstNode>,
        body: Vec<AstNode>,
        orelse: Vec<AstNode>,
    },
    For {
        var: String,
        iter: Box<AstNode>,
        body: Vec<AstNode>,
        orelse: Vec<AstNode>,
        is_async: bool,
    },
    Try {
        body: Vec<AstNode>,
        handlers: Vec<Handler>,
        orelse: Vec<AstNode>,
        finalbody: Vec<AstNode>,
    },
    With {
        items: Vec<(AstNode, Option<String>)>,
        body: Vec<AstNode>,
        is_async: bool,
    },
    Match {
        subject: Box<AstNode>,
        cases: Vec<MatchCase>,
    },
    Return(Option<Box<AstNode>>),
    Raise {
        exc: Option<Box<AstNode>>,
        cause: Option<Box<AstNode>>,
    },
    Assert {
        test: Box<AstNode>,
        msg: Option<Box<AstNode>>,
    },
    Delete(Vec<AstNode>),
    Global(Vec<String>),
    Nonlocal(Vec<String>),
    Break,
    Continue,
    Pass,
    Def {
        name: String,
        params: Vec<Parameter>,
        returns: Option<Box<AstNode>>,
        body: Vec<AstNode>,
        is_async: bool,
    },
    DecoratedDef {
        decorators: Vec<AstNode>,
        name: String,
        params: Vec<Parameter>,
        returns: Option<Box<AstNode>>,
        body: Vec<AstNode>,
        is_async: bool,
    },
    Class {
        name: String,
        bases: Vec<AstNode>,
        body: Vec<AstNode>,
    },
    DecoratedClass {
        decorators: Vec<AstNode>,
        name: String,
        bases: Vec<AstNode>,
        body: Vec<AstNode>,
    },

    // ===== 导入 =====
    Import {
        modules: Vec<(String, Option<String>)>,
    },
    ImportFrom {
        module: String,
        names: Vec<(String, Option<String>)>,
    },
}

#[derive(Debug)]
pub enum DictItem {
    Pair(AstNode, AstNode),
    Unpack(AstNode),
}

#[derive(Debug)]
pub struct Handler {
    pub exc: Option<AstNode>,
    pub name: Option<String>,
    pub body: Vec<AstNode>,
}

#[derive(Debug)]
pub struct MatchCase {
    pub pattern: Pattern,
    pub guard: Option<AstNode>,
    pub body: Vec<AstNode>,
}

#[derive(Debug)]
pub struct Comprehension {
    pub target: String,
    pub iter: AstNode,
    pub ifs: Vec<AstNode>,
    pub is_async: bool,
}

#[derive(Debug)]
pub enum Parameter {
    Normal(String),
    Default(String, Box<AstNode>),
    Annotated(String, Box<AstNode>),
    AnnotatedDefault(String, Box<AstNode>, Box<AstNode>),
    Args(Option<String>, Option<Box<AstNode>>),
    Kwargs(String, Option<Box<AstNode>>),
    /// 仅关键字参数分隔符 `/`
    PosOnly,
}

#[derive(Debug)]
pub enum Pattern {
    Literal(AstNode),
    Capture(String),
    Wildcard,
    /// 点分名称的值模式，如 Color.RED
    Value(String),
    Or(Vec<Pattern>),
    Sequence(Vec<Pattern>),
    Mapping(Vec<(AstNode, Pattern)>, Option<String>),
    Class {
        name: String,
        positional: Vec<Pattern>,
        keywords: Vec<(String, Pattern)>,
    },
    As(Box<Pattern>, String),
    Star(String),
}
