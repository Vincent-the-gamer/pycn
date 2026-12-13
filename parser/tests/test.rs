use parser::{chinese_to_digits::chinese_to_digits, parse_pycn};

#[test]
fn cn_to_digits() {
    let chinese_num: String = "零点一".to_string();
    let result = chinese_to_digits(chinese_num);
    println!("{}", result);
}

#[test]
fn transpiles_statements_and_expressions() {
    let source = r#"
当 计数 小于 三：
    计数 加等于 一
否则：
    过

尝试：
    举起 值错误("坏了")
意外情况 值错误 作为 错误：
    打印(错误)
否则：
    过
最终：
    过

带上 打开("a") 作为 文件， 打开("b") 作为 其它：
    过

匹配 值：
    情况 一 | 二：
        过
    情况 {"键": 结果, **其余}：
        过
    情况 学生(姓名=名字)：
        过
    情况 其它值 如果 其它值 大于 零：
        过
    情况 _：
        过

打印(【x 乘 x 迭代 x 在 范围(十) 如果 x 取余 二 等于 零】)
打印(一 小于 二 小于 三)
打印(四 不在 列表一)
打印(甲 不是 乙)
"#;
    let python = parse_pycn(source);

    assert!(python.contains("while 计数 < 3:"));
    assert!(python.contains("计数 += 1"));
    assert!(python.contains("else:\n    pass"));
    assert!(python.contains("try:"));
    assert!(python.contains("raise ValueError(\"坏了\")"));
    assert!(python.contains("except ValueError as 错误:"));
    assert!(python.contains("else:\n    pass"));
    assert!(python.contains("finally:\n    pass"));
    assert!(python.contains("with open(\"a\") as 文件, open(\"b\") as 其它:"));
    assert!(python.contains("match 值:"));
    assert!(python.contains("case 1 | 2:"));
    assert!(python.contains("case {\"键\": 结果, **其余}:"));
    assert!(python.contains("case 学生(姓名=名字):"));
    assert!(python.contains("case 其它值 if 其它值 > 0:"));
    assert!(python.contains("case _:"));
    assert!(python.contains("[x * x for x in range(10) if x % 2 == 0]"));
    assert!(python.contains("1 < 2 < 3"));
    assert!(python.contains("4 not in 列表一"));
    assert!(python.contains("甲 is not 乙"));
}

#[test]
fn transpiles_function_signatures_and_keyword_arguments() {
    let source = r#"
定义 f(甲, 乙 赋值为 二, *参数, 丙 赋值为 四, **键值对参数):
    返回 甲

定义 g(甲, /, 乙, *, 丙):
    返回 甲

f(一, 丙 赋值为 五)
g(一, 二, 丙 赋值为 三)
"#;
    let python = parse_pycn(source);

    assert!(python.contains("def f(甲, 乙=2, *参数, 丙=4, **键值对参数):"));
    assert!(python.contains("def g(甲, /, 乙, *, 丙):"));
    assert!(python.contains("f(1, 丙=5)"));
    assert!(python.contains("g(1, 2, 丙=3)"));
}

#[test]
fn transpiles_corrected_translations() {
    let source = r#"
打印(求值("一 加 一"))
打印(变量表())
打印(本地变量表())
打印(全局变量表())
打印(非 真)
如果 甲 不是 乙 和 一 不在 【】：
    过
"#;
    let python = parse_pycn(source);

    assert!(python.contains("eval(\"一 加 一\")"));
    assert!(python.contains("vars()"));
    assert!(python.contains("locals()"));
    assert!(python.contains("globals()"));
    assert!(python.contains("(not True)"));
    assert!(python.contains("甲 is not 乙 and 1 not in []"));
}

#[test]
fn keeps_multiline_containers_and_drops_inline_comments() {
    let source = r#"
数据 赋值为 [
    一， # 第一个
    二，
]
打印(数据)  # 行内注释不应成为代码
"#;
    let python = parse_pycn(source);

    assert!(python.contains("数据 = [1, 2]"));
    assert!(!python.contains("第一个"));
    assert!(!python.contains("行内注释"));
}

#[test]
fn transpiles_extended_literals() {
    let source = r#"
数字 赋值为 0xFF 加 0o17 加 0b1010 加 1_000 加 1.5e-3 加 3j
原文 赋值为 r"a\nb"
字节 赋值为 b"abc"
省略 赋值为 ...
打印(数字, 原文, 字节, 省略)
"#;
    let python = parse_pycn(source);

    assert!(python.contains("0xFF + 0o17 + 0b1010 + 1_000 + 1.5e-3 + 3j"));
    assert!(python.contains(r#"r"a\nb""#));
    assert!(python.contains(r#"b"abc""#));
    assert!(python.contains("省略 = ..."));
}

#[test]
fn transpiles_walrus_adjacent_strings_and_match_tuple() {
    let source = r#"
如果 (n 海象 整数(输入())) 大于 零：
    打印(n)

文本 赋值为 "a" "b"
小数一 赋值为 .5
小数二 赋值为 1.
打印(x 海象 一)

匹配 甲, 乙：
    情况 一, 二：
        过
"#;
    let python = parse_pycn(source);

    assert!(python.contains("(n := int(input()))"));
    assert!(python.contains(r#""a" "b""#));
    assert!(python.contains("小数一 = .5"));
    assert!(python.contains("小数二 = 1."));
    assert!(python.contains("(x := 1)"));
    assert!(python.contains("match (甲, 乙):"));
}

#[test]
fn keeps_clauses_after_blank_lines_and_comments() {
    let source = r#"
如果 真：
    打印("a")

# comment before else
否则：
    打印("b")

尝试：
    打印("t")

意外情况：
    打印("e")

最终：
    打印("f")
"#;
    let python = parse_pycn(source);

    assert!(python.contains("else:\n    print(\"b\")"));
    assert!(python.contains("except:\n    print(\"e\")"));
    assert!(python.contains("finally:\n    print(\"f\")"));
}

#[test]
fn transpiles_expression_lists_in_statements() {
    let source = r#"
定义 f():
    返回 一, 二

定义 g():
    产出 一, 二

定义 h():
    返回 *【一】, 二

迭代 x 在 一, 二：
    过
"#;
    let python = parse_pycn(source);

    assert!(python.contains("return (1, 2)"));
    assert!(python.contains("yield (1, 2)"));
    assert!(python.contains("return (*[1], 2)"));
    assert!(python.contains("for x in (1, 2):"));
}

#[test]
fn match_and_case_are_soft_keywords() {
    let source = r#"
导入 re
打印(re.match("a", "a"))

match 赋值为 一
打印(match)

定义 f(match, case):
    返回 match

f(match 赋值为 一, case 赋值为 二)
"#;
    let python = parse_pycn(source);

    assert!(python.contains("re.match(\"a\", \"a\")"));
    assert!(python.contains("match = 1"));
    assert!(python.contains("print(match)"));
    assert!(python.contains("def f(match, case):"));
    assert!(python.contains("return match"));
    assert!(python.contains("f(match=1, case=2)"));
}

#[test]
fn transpiles_open_and_grouped_match_patterns() {
    let source = r#"
匹配 值：
    情况 x, y：
        打印(x, y)
    情况 (一 | 二)：
        过
    情况 (三)：
        过
"#;
    let python = parse_pycn(source);

    assert!(python.contains("case [x, y]:"));
    assert!(python.contains("case 1 | 2:"));
    assert!(!python.contains("case [1 | 2]:"));
    assert!(python.contains("case 3:"));
}

#[test]
fn builtin_names_stay_consistent_in_binding_and_reference_positions() {
    let source = r#"
定义 f(长度):
    返回 长度

迭代 长度 在 范围(三)：
    打印(长度)
"#;
    let python = parse_pycn(source);

    assert!(python.contains("def f(len):\n    return len"));
    assert!(python.contains("for len in range(3):\n    print(len)"));
}

#[test]
fn transpiles_annotations_and_tuple_subscripts() {
    let source = r#"
定义 f(甲：整数, 乙：字符串 赋值为 "x", *参数：整数, **键值对参数：整数) -> 整数：
    返回 甲

变量：整数 赋值为 一
变量二：列表[整数] 赋值为 【一】
变量三：字典[字符串, 整数] 赋值为 {"a": 一}
"#;
    let python = parse_pycn(source);

    assert!(
        python.contains("def f(甲: int, 乙: str=\"x\", *参数: int, **键值对参数: int) -> int:")
    );
    assert!(python.contains("变量: int = 1"));
    assert!(python.contains("变量二: list[int] = [1]"));
    assert!(python.contains("变量三: dict[str, int] = {\"a\": 1}"));
}
