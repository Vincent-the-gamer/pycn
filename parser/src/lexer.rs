use crate::chinese_to_digits::chinese_to_digits;
use logos::Logos;

#[derive(Logos, Debug, PartialEq, Clone)]
pub enum Token {
    // ===== 关键字 =====
    #[token("def")]
    #[token("定义")]
    Def,
    #[token("if")]
    #[token("如果")]
    If,
    #[token("else")]
    #[token("否则")]
    Else,
    #[token("elif")]
    #[token("要不然")]
    Elif,
    #[token("for")]
    #[token("迭代")]
    For,
    #[token("while")]
    #[token("当")]
    While,
    #[token("in")]
    #[token("在")]
    In,
    #[token("is")]
    #[token("是")]
    Is,
    #[token("不是")]
    IsNot,
    #[token("不在")]
    NotIn,
    #[token("not")]
    #[token("非")]
    Not,
    #[token("and")]
    #[token("和")]
    And,
    #[token("or")]
    #[token("或")]
    Or,
    #[token("None")]
    #[token("空")]
    None,
    #[token("True")]
    #[token("真")]
    True,
    #[token("False")]
    #[token("假")]
    False,
    #[token("return")]
    #[token("返回")]
    Return,
    #[token("break")]
    #[token("跳出")]
    Break,
    #[token("continue")]
    #[token("继续")]
    Continue,
    #[token("pass")]
    #[token("过")]
    Pass,
    #[token("import")]
    #[token("导入")]
    Import,
    #[token("from")]
    #[token("从")]
    From,
    #[token("as")]
    #[token("作为")]
    As,
    #[token("class")]
    #[token("类")]
    Class,
    #[token("try")]
    #[token("尝试")]
    Try,
    #[token("except")]
    #[token("意外情况")]
    Except,
    #[token("finally")]
    #[token("最终")]
    Finally,
    #[token("raise")]
    #[token("举起")]
    Raise,
    #[token("assert")]
    #[token("断言")]
    Assert,
    #[token("del")]
    #[token("删除")]
    Del,
    #[token("global")]
    #[token("全局的")]
    Global,
    #[token("nonlocal")]
    #[token("非局部")]
    Nonlocal,
    #[token("lambda")]
    #[token("拉姆达")]
    Lambda,
    #[token("yield")]
    #[token("产出")]
    Yield,
    #[token("await")]
    #[token("等待")]
    Await,
    #[token("async")]
    #[token("异步的")]
    #[token("异步")]
    Async,
    #[token("with")]
    #[token("带上")]
    With,
    #[token("match")]
    #[token("匹配")]
    Match,
    #[token("case")]
    #[token("情况")]
    Case,

    // 内置函数
    BuiltInFunc(String),

    // 标识符
    #[regex(r"[a-zA-Z_\u4e00-\u9fa5][a-zA-Z0-9_\u4e00-\u9fa5]*")]
    Identifier,

    // 数字
    #[regex(r"0[xX][0-9a-fA-F_]+")]
    HexInteger,
    #[regex(r"0[bB][01_]+")]
    BinaryInteger,
    #[regex(r"0[oO][0-7_]+")]
    OctalInteger,
    #[regex(r"[0-9][0-9_]*\.[0-9_]*([eE][+-]?[0-9_]+)?")]
    #[regex(r"\.[0-9][0-9_]*([eE][+-]?[0-9_]+)?")]
    #[regex(r"[0-9][0-9_]*[eE][+-]?[0-9_]+")]
    Float,
    #[regex(r"([0-9][0-9_]*(\.[0-9_]*)?|\.[0-9][0-9_]*)([eE][+-]?[0-9_]+)?[jJ]")]
    Complex,
    #[regex(r"[0-9][0-9_]*")]
    Integer,
    // 中文数字（包括：零一二三四五六七八九十百千万等）
    #[regex(
        r"[负点零一二三四五六七八九十百千万亿壹贰叁肆伍陆柒捌玖拾佰仟]+",
        priority = 3
    )]
    ChineseNumber,
    // 字符串：支持 f/r/b/u 前缀、英文单双引号和中文单双引号
    #[regex(r#"[rRbBuUfF]{0,2}'([^'\\]|\\.)*'"#)]
    #[regex(r#"[rRbBuUfF]{0,2}"([^"\\]|\\.)*""#)]
    #[regex(r#"“([^“”\\]|\\.)*”"#)]
    #[regex(r#"”([^“”\\]|\\.)*“"#)]
    #[regex(r#"“([^“”\\]|\\.)*“"#)]
    #[regex(r#"”([^“”\\]|\\.)*”"#)]
    #[regex(r#"‘([^‘’\\]|\\.)*’"#)]
    #[regex(r#"’([^‘’\\]|\\.)*‘"#)]
    String,

    // ===== 运算符和分隔符 =====
    #[token("**")]
    #[token("取幂")]
    Pow,
    #[token("//")]
    #[token("地板除")]
    FloorDiv,
    #[token("%")]
    #[token("取余")]
    #[token("取模")]
    Mod,
    #[token("+=")]
    #[token("加等于")]
    PlusEqual,
    #[token("-=")]
    #[token("减等于")]
    MinusEqual,
    #[token("*=")]
    #[token("乘等于")]
    StarEqual,
    #[token("/=")]
    #[token("除以等于")]
    SlashEqual,
    #[token("//=")]
    #[token("地板除等于")]
    FloorDivEqual,
    #[token("%=")]
    #[token("取余等于")]
    #[token("取模等于")]
    ModEqual,
    #[token("**=")]
    #[token("取幂等于")]
    PowEqual,
    #[token("&=")]
    #[token("按位与等于")]
    BitwiseAndEqual,
    #[token("|=")]
    #[token("按位或等于")]
    BitwiseOrEqual,
    #[token("^=")]
    #[token("按位异或等于")]
    BitwiseXorEqual,
    #[token("<<=")]
    #[token("左移等于")]
    LeftShiftEqual,
    #[token(">>=")]
    #[token("右移等于")]
    RightShiftEqual,
    #[token(":=")]
    #[token("海象")]
    Walrus,
    #[token("=")]
    #[token("赋值为")]
    Equal,
    #[token("+")]
    #[token("加")]
    Plus,
    #[token("-")]
    #[token("减")]
    Minus,
    #[token("*")]
    #[token("乘")]
    Star,
    #[token("/")]
    #[token("除以")]
    Slash,
    #[token("&")]
    #[token("按位与")]
    BitwiseAnd,
    #[token("|")]
    #[token("按位或")]
    BitwiseOr,
    #[token("^")]
    #[token("按位异或")]
    BitwiseXor,
    #[token("~")]
    #[token("按位取反")]
    BitwiseNot,
    #[token("<<")]
    #[token("左移")]
    LeftShift,
    #[token(">>")]
    #[token("右移")]
    RightShift,
    #[token(".")]
    Dot,
    #[token("(")]
    #[token("（")]
    LParen,
    #[token(")")]
    #[token("）")]
    RParen,
    #[token(":")]
    #[token("：")]
    Colon,
    #[token(",")]
    #[token("，")]
    Comma,
    #[token("==")]
    #[token("等于")]
    DoubleEqual,
    #[token("!=")]
    #[token("！=")]
    #[token("不等于")]
    NotEqual,
    #[token("<")]
    #[token("《")]
    #[token("小于")]
    Less,
    #[token("<=")]
    #[token("《=")]
    #[token("小于等于")]
    LessEqual,
    #[token(">")]
    #[token("》")]
    #[token("大于")]
    Greater,
    #[token(">=")]
    #[token("》=")]
    #[token("大于等于")]
    GreaterEqual,
    #[token("[")]
    #[token("【")]
    LBracket,
    #[token("]")]
    #[token("】")]
    RBracket,
    #[token("{")]
    LBrace,
    #[token("}")]
    RBrace,
    #[token("@")]
    #[token("装饰")]
    At,
    #[token("...")]
    Ellipsis,
    #[token("->")]
    #[token("箭头")]
    Arrow,
    #[token(";")]
    #[token("；")]
    Semicolon,
    #[regex(r"#[^\n]*")]
    Comment,
    #[token("\n")]
    Newline,
    Indent,
    Dedent,
    #[regex(r"[ \t\r]+", logos::skip)]
    Error,
}

/// 内置函数中文名到 Python 名字的映射。
fn builtin_name(chinese: &str) -> Option<&'static str> {
    Some(match chinese {
        // 基础输入输出
        "打印" | "print" => "print",
        "输入" | "input" => "input",
        "打开" | "open" => "open",
        "执行" | "exec" => "exec",
        "求值" | "eval" => "eval",

        // 数字与字符串
        "整数" | "int" => "int",
        "小数" | "float" => "float",
        "复数" | "complex" => "complex",
        "字符串" | "str" => "str",
        "真假" | "bool" => "bool",
        "字节" | "bytes" => "bytes",
        "字节数组" | "bytearray" => "bytearray",
        "字符" | "chr" => "chr",
        "码位" | "ord" => "ord",
        "十六进制" | "hex" => "hex",
        "八进制" | "oct" => "oct",
        "二进制" | "bin" => "bin",
        "四舍五入" | "round" => "round",
        "绝对值" | "abs" => "abs",
        "求幂" | "pow" => "pow",
        "除余" | "divmod" => "divmod",

        // 容器
        "长度" | "len" => "len",
        "列表" | "list" => "list",
        "字典" | "dict" => "dict",
        "集合" | "set" => "set",
        "冻结集合" | "frozenset" => "frozenset",
        "元组" | "tuple" => "tuple",
        "范围" | "range" => "range",
        "索引迭代" | "enumerate" => "enumerate",
        "拉链" | "zip" => "zip",
        "映射" | "map" => "map",
        "过滤" | "filter" => "filter",
        "排序" | "sorted" => "sorted",
        "反向" | "reversed" => "reversed",
        "求和" | "sum" => "sum",
        "最小值" | "min" => "min",
        "最大值" | "max" => "max",
        "全部为真" | "all" => "all",
        "有一个为真" | "any" => "any",
        "切片" | "slice" => "slice",
        "迭代器" | "iter" => "iter",
        "下一个" | "next" => "next",

        // 对象与反射
        "类型" | "type" => "type",
        "实例判断" | "isinstance" => "isinstance",
        "子类判断" | "issubclass" => "issubclass",
        "编号" | "id" => "id",
        "哈希" | "hash" => "hash",
        "帮助" | "help" => "help",
        "目录" | "dir" => "dir",
        "变量表" | "vars" => "vars",
        "本地变量表" | "locals" => "locals",
        "全局变量表" | "globals" => "globals",
        "属性获取" | "getattr" => "getattr",
        "属性设置" | "setattr" => "setattr",
        "属性存在" | "hasattr" => "hasattr",
        "属性删除" | "delattr" => "delattr",
        "可调用" | "callable" => "callable",
        "原样" | "repr" => "repr",
        "格式化" | "format" => "format",

        // 类
        "父类" | "super" => "super",
        "对象" | "object" => "object",
        "类方法" | "classmethod" => "classmethod",
        "静态方法" | "staticmethod" => "staticmethod",
        "属性" | "property" => "property",

        // 常用异常
        "异常" | "Exception" => "Exception",
        "值错误" | "ValueError" => "ValueError",
        "类型错误" | "TypeError" => "TypeError",
        "键错误" | "KeyError" => "KeyError",
        "索引错误" | "IndexError" => "IndexError",
        "属性错误" | "AttributeError" => "AttributeError",
        "名称错误" | "NameError" => "NameError",
        "零除错误" | "ZeroDivisionError" => "ZeroDivisionError",
        "文件未找到错误" | "FileNotFoundError" => "FileNotFoundError",
        "导入错误" | "ImportError" => "ImportError",
        "运行时错误" | "RuntimeError" => "RuntimeError",
        "停止迭代" | "StopIteration" => "StopIteration",
        "断言错误" | "AssertionError" => "AssertionError",

        // Python 魔法方法
        "魔法初始化" | "__init__" => "__init__",
        "魔法新建" | "__new__" => "__new__",
        "魔法销毁" | "__del__" => "__del__",
        "魔法字符串表示" | "__str__" => "__str__",
        "魔法表达式" | "__repr__" => "__repr__",
        "魔法字节表示" | "__bytes__" => "__bytes__",
        "魔法格式化" | "__format__" => "__format__",
        "魔法等于" | "__eq__" => "__eq__",
        "魔法不等于" | "__ne__" => "__ne__",
        "魔法小于" | "__lt__" => "__lt__",
        "魔法小于等于" | "__le__" => "__le__",
        "魔法大于" | "__gt__" => "__gt__",
        "魔法大于等于" | "__ge__" => "__ge__",
        "魔法哈希" | "__hash__" => "__hash__",
        "魔法布尔" | "__bool__" => "__bool__",
        "魔法属性获取" | "__getattr__" => "__getattr__",
        "魔法属性设置" | "__setattr__" => "__setattr__",
        "魔法属性删除" | "__delattr__" => "__delattr__",
        "魔法属性获取项" | "__getitem__" => "__getitem__",
        "魔法属性设置项" | "__setitem__" => "__setitem__",
        "魔法属性删除项" | "__delitem__" => "__delitem__",
        "魔法长度" | "__len__" => "__len__",
        "魔法可迭代" | "__iter__" => "__iter__",
        "魔法迭代下一个" | "__next__" => "__next__",
        "魔法反转" | "__reversed__" => "__reversed__",
        "魔法包含" | "__contains__" => "__contains__",
        "魔法加" | "__add__" => "__add__",
        "魔法减" | "__sub__" => "__sub__",
        "魔法乘" | "__mul__" => "__mul__",
        "魔法除" | "__truediv__" => "__truediv__",
        "魔法地板除" | "__floordiv__" => "__floordiv__",
        "魔法取余" | "__mod__" => "__mod__",
        "魔法取幂" | "__pow__" => "__pow__",
        "魔法左移" | "__lshift__" => "__lshift__",
        "魔法右移" | "__rshift__" => "__rshift__",
        "魔法按位与" | "__and__" => "__and__",
        "魔法按位或" | "__or__" => "__or__",
        "魔法按位异或" | "__xor__" => "__xor__",
        "魔法取反" | "__invert__" => "__invert__",
        "魔法可调用" | "__call__" => "__call__",
        "魔法进入" | "__enter__" => "__enter__",
        "魔法退出" | "__exit__" => "__exit__",
        "魔法拷贝" | "__copy__" => "__copy__",
        "魔法深拷贝" | "__deepcopy__" => "__deepcopy__",
        "魔法名称" | "__name__" => "__name__",
        "魔法索引" | "__index__" => "__index__",
        "魔法整数" | "__int__" => "__int__",
        "魔法小数" | "__float__" => "__float__",
        "魔法绝对值" | "__abs__" => "__abs__",
        "魔法负" | "__neg__" => "__neg__",
        "魔法正" | "__pos__" => "__pos__",
        _ => return Option::None,
    })
}

/// 统计行首缩进，tab 按 8 个空格计算。
fn count_indent(line: &str) -> usize {
    let mut spaces = 0;
    for c in line.chars() {
        match c {
            ' ' => spaces += 1,
            '\t' => spaces += 8,
            _ => break,
        }
    }
    spaces
}

/// 括号深度变化（用于支持跨行表达式）。
fn depth_delta(token: &Token) -> i32 {
    match token {
        Token::LParen | Token::LBracket | Token::LBrace => 1,
        Token::RParen | Token::RBracket | Token::RBrace => -1,
        _ => 0,
    }
}

pub fn lex(input: &str) -> Vec<(Token, String)> {
    use Token::*;
    let mut tokens = Vec::new();
    let mut indents = vec![0usize];
    let mut pending_newline = false;
    let mut depth: i32 = 0;

    for line in input.lines() {
        let trimmed = line.trim_start();
        let in_brackets = depth > 0;

        if !in_brackets {
            let spaces = count_indent(line);
            // 跳过空行和注释行
            if trimmed.is_empty() || trimmed.starts_with('#') {
                pending_newline = true;
                continue;
            }
            let current = *indents.last().unwrap();
            if spaces > current {
                indents.push(spaces);
                tokens.push((Indent, "<INDENT>".to_string()));
            } else if spaces < current {
                while spaces < *indents.last().unwrap() {
                    indents.pop();
                    tokens.push((Dedent, "<DEDENT>".to_string()));
                }
            }
        } else if trimmed.is_empty() || trimmed.starts_with('#') {
            // 括号内的空行/注释行直接忽略
            continue;
        }

        let mut lexer = Token::lexer(trimmed);
        let mut first_token = true;
        while let Some(res) = lexer.next() {
            let Ok(mut tok) = res else { continue };
            let slice = lexer.slice().to_string();

            // 行内注释：丢弃本行剩余内容
            if let Token::Comment = tok {
                break;
            }

            if let Token::Identifier = tok {
                if let Some(eng) = builtin_name(&slice) {
                    tok = Token::BuiltInFunc(eng.to_string());
                }
            }

            if first_token && pending_newline && depth == 0 {
                tokens.push((Newline, "\n".to_string()));
                pending_newline = false;
            }
            first_token = false;

            // 分号等价于换行
            if let Token::Semicolon = tok {
                tokens.push((Newline, "\n".to_string()));
                continue;
            }

            match tok {
                // 十六进制 / 八进制 / 二进制字面量统一按 Python 原文输出
                Token::HexInteger | Token::BinaryInteger | Token::OctalInteger => {
                    tokens.push((Integer, slice));
                }
                // 中文数字转换为阿拉伯数字
                Token::ChineseNumber => {
                    let converted = chinese_to_digits(slice.clone());
                    if converted.contains('.') {
                        tokens.push((Float, converted));
                    } else {
                        tokens.push((Integer, converted));
                    }
                }
                _ => {
                    depth = (depth + depth_delta(&tok)).max(0);
                    tokens.push((tok, slice));
                }
            }
        }

        if depth == 0 {
            tokens.push((Newline, "\n".to_string()));
        }
    }

    // 文件结尾补齐所有 dedent
    while indents.len() > 1 {
        indents.pop();
        tokens.push((Dedent, "<DEDENT>".to_string()));
    }
    tokens
}
