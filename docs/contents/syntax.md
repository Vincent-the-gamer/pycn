---
layout: doc
title: "Syntax Reference"
lastUpdated: true
---

# Syntax Reference

PyCN keeps Python's syntax and replaces its vocabulary. English keywords are still accepted, and half-width and full-width punctuation can be mixed freely.

This page lists what the current parser implements. For a quick look at runnable code, see the [examples](./basic-usage.md#examples).

## Statements

| PyCN | Python |
|------|--------|
| `定义 函数名（参数）：` | `def name(params):` |
| `定义 函数名（参数） 箭头 类型：` | `def name(params) -> type:` |
| `异步的 定义 函数名（参数）：` | `async def name(params):` |
| `类 类名：` / `类 类名（基类）：` | `class Name:` / `class Name(Base):` |
| `如果 条件：` / `要不然 条件：` / `否则：` | `if` / `elif` / `else` |
| `迭代 变量 在 可迭代对象：` / `否则：` | `for var in iterable:` / `for ... else:` |
| `当 条件：` / `否则：` | `while cond:` / `while ... else:` |
| `尝试：` / `意外情况 ...：` / `否则：` / `最终：` | `try` / `except` / `else` / `finally` |
| `带上 表达式 作为 名称：` | `with expr as name:` |
| `异步的 带上 ...：` | `async with ...:` |
| `匹配 值：` / `情况 模式：` | `match value:` / `case pattern:` |
| `返回 值` / `返回` | `return value` / `return` |
| `举起 异常` / `举起 异常 从 原因` | `raise exc` / `raise exc from cause` |
| `断言 条件` / `断言 条件， "消息"` | `assert cond` / `assert cond, "message"` |
| `删除 目标` | `del target` |
| `全局的 名称` / `非局部 名称` | `global name` / `nonlocal name` |
| `产出 值` / `产出 从 迭代器` | `yield value` / `yield from iterable` |
| `跳出` / `继续` / `过` | `break` / `continue` / `pass` |
| `导入 模块 作为 别名` | `import module as alias` |
| `从 模块 导入 名称 作为 别名` | `from module import name as alias` |
| `拉姆达 参数：表达式` | `lambda params: expression` |
| `@装饰器` / `装饰 装饰器` | `@decorator` |
| `变量 赋值为 值` | `variable = value` |
| `变量：类型 赋值为 值` / `变量：类型` | `variable: type = value` / `variable: type` |
| `变量 加等于 值` | `variable += value` |
| `甲，乙 赋值为 乙，甲` | `a, b = b, a` |
| `第一，*其余 赋值为 列表` | `first, *rest = items` |
| `对象.属性 赋值为 值` | `obj.attr = value` |
| `字典【键】赋值为 值` | `d[key] = value` |

Function parameters support defaults, annotations, `*参数` for `*args`, `**键值对参数` for `**kwargs`, bare `*` for keyword-only parameters, and `/` for positional-only parameters. Chinese names are kept as-is, except that built-in names used as variables are emitted with their Python names (`长度` becomes `len`) so binding and reference positions agree. For example: `定义 f(甲：整数, 丙 赋值为 一) 箭头 整数：` becomes `def f(甲: int, 丙=1) -> int:`.

Calls support positional arguments, keyword arguments (`名称=值`), `*` and `**` unpacking, and generator expressions.

## Keywords

| PyCN | Python | Notes |
|------|--------|-------|
| `定义` | `def` | Function definition |
| `异步的` / `异步` | `async` | Async functions, `async for`, `async with` |
| `如果` | `if` | |
| `要不然` | `elif` | |
| `否则` | `else` | |
| `迭代` | `for` | Multiple loop variables are supported |
| `当` | `while` | |
| `在` | `in` | Membership / loop |
| `不在` | `not in` | Membership |
| `是` | `is` | Identity |
| `不是` | `is not` | Identity |
| `非` | `not` | Unary negation |
| `和` | `and` | |
| `或` | `or` | |
| `空` | `None` | |
| `真` | `True` | |
| `假` | `False` | |
| `返回` | `return` | |
| `跳出` | `break` | |
| `继续` | `continue` | |
| `过` | `pass` | |
| `导入` | `import` | |
| `从` | `from` | |
| `作为` | `as` | |
| `类` | `class` | |
| `尝试` | `try` | |
| `意外情况` | `except` | |
| `最终` | `finally` | |
| `举起` | `raise` | |
| `断言` | `assert` | |
| `删除` | `del` | |
| `全局的` | `global` | |
| `非局部` | `nonlocal` | |
| `拉姆达` | `lambda` | Anonymous function |
| `产出` | `yield` | |
| `等待` | `await` | |
| `带上` | `with` | |
| `匹配` | `match` | Structural pattern matching |
| `情况` | `case` | |
| `装饰` | `@` | Decorator token |
| `海象` | `:=` | Assignment expression |
| `箭头` | `->` | Return annotation |

`不是` now means `is not`; use `非` for unary `not`.

## Operators

| PyCN | Python | Notes |
|------|--------|-------|
| `加` | `+` | |
| `减` | `-` | |
| `乘` | `*` | |
| `除以` | `/` | |
| `地板除` | `//` | |
| `取余` / `取模` | `%` | |
| `取幂` | `**` | Right-associative |
| `赋值为` | `=` | Assignment |
| `加等于` / `减等于` / `乘等于` | `+=` / `-=` / `*=` | Augmented assignment |
| `除以等于` / `地板除等于` | `/=` / `//=` | Augmented assignment |
| `取余等于` / `取幂等于` | `%=` / `**=` | Augmented assignment |
| `等于` | `==` | |
| `不等于` / `！=` | `!=` | |
| `小于` / `《` | `<` | |
| `小于等于` / `《=` | `<=` | |
| `大于` / `》` | `>` | |
| `大于等于` / `》=` | `>=` | |
| `按位与` | `&` | |
| `按位或` | `|` | |
| `按位异或` | `^` | |
| `按位取反` | `~` | Unary |
| `左移` | `<<` | |
| `右移` | `>>` | |
| `和` | `and` | |
| `或` | `or` | |
| `非` | `not` | Unary |
| `是` / `不是` | `is` / `is not` | |
| `在` / `不在` | `in` / `not in` | |

Comparison operators can be chained: `一 小于 二 小于 三` becomes `1 < 2 < 3`.

Assignment expressions use `海象` (or `:=`): `打印(甲 海象 一)` prints the assigned value and binds `甲`.

## Punctuation and literals

Chinese punctuation is optional: the lexer accepts both forms in the same file.

| PyCN | Python |
|------|--------|
| `（` `）` | `(` `)` |
| `【` `】` | `[` `]` |
| `，` | `,` |
| `：` | `:` |
| `“…”` / `‘…’` | `"..."` / `'...'` |
| `《` `》` | `<` `>` in comparisons |
| `！=` | `!=` |
| `；` / `;` | statement separator |
| `# …` | line comment |

Braces `{` `}`, the dot `.` and the decorator `@` stay half-width.

Expressions can continue across lines inside parentheses, brackets and braces. Inline comments are discarded. An empty brace literal `{}` is an empty dict; use `集合()` for an empty set.

Data literals follow Python's model:

- Numbers can be written in Arabic or Chinese numerals: `十二`, `一百`, `零点一`, `负零点五`.
- Python numeric forms are accepted: underscores (`1_000`), hex/octal/binary (`0xFF`, `0o17`, `0b1010`), exponent floats (`1.5e-3`), and complex literals (`3j`).
- Strings accept ASCII or Chinese quotes, with `f`, `r`, `b` and `u` prefixes such as `f"..."` and `rb"..."`.
- `...` (Ellipsis) is a literal.
- Lists use `【】`, dictionaries and sets use `{}`, and tuples use `()`.
- `真`, `假` and `空` map to `True`, `False` and `None`.
- List, set and dict comprehensions use the Python order: `【x 乘 x 迭代 x 在 范围(十) 如果 x 大于 零】`.
- Generator expressions use `()`.

```pycn
名字 赋值为 “张三”
成绩 赋值为 【九十，八十五，一百】
信息 赋值为 {"姓名": 名字, "成绩": 成绩}
打印（f"{名字} 的成绩是 {成绩【零】}"）
```

## Built-in functions

| PyCN | Python | PyCN | Python |
|------|--------|------|--------|
| `打印` | `print` | `范围` | `range` |
| `整数` | `int` | `小数` | `float` |
| `字符串` | `str` | `输入` | `input` |
| `真假` | `bool` | `复数` | `complex` |
| `长度` | `len` | `列表` | `list` |
| `字典` | `dict` | `集合` | `set` |
| `元组` | `tuple` | `索引迭代` | `enumerate` |
| `求值` | `eval` | `求和` | `sum` |
| `最小值` | `min` | `最大值` | `max` |
| `绝对值` | `abs` | `全部为真` | `all` |
| `有一个为真` | `any` | `映射` | `map` |
| `过滤` | `filter` | `拉链` | `zip` |
| `打开` | `open` | `执行` | `exec` |
| `类型` | `type` | `实例判断` | `isinstance` |
| `子类判断` | `issubclass` | `目录` | `dir` |
| `变量表` | `vars` | `本地变量表` | `locals` |
| `全局变量表` | `globals` | `帮助` | `help` |
| `编号` | `id` | `排序` | `sorted` |
| `反向` | `reversed` | `切片` | `slice` |
| `父类` | `super` | `对象` | `object` |
| `类方法` | `classmethod` | `静态方法` | `staticmethod` |
| `属性` | `property` | `异常` | `Exception` |
| `字符` | `chr` | `码位` | `ord` |
| `十六进制` | `hex` | `二进制` | `bin` |
| `八进制` | `oct` | `除余` | `divmod` |
| `字节` | `bytes` | `字节数组` | `bytearray` |
| `冻结集合` | `frozenset` | `迭代器` | `iter` |
| `下一个` | `next` | `哈希` | `hash` |
| `可调用` | `callable` | | |
| `四舍五入` | `round` | `求幂` | `pow` |
| `属性获取` | `getattr` | `属性设置` | `setattr` |
| `属性存在` | `hasattr` | `属性删除` | `delattr` |
| `原样` | `repr` | `格式化` | `format` |

Common exceptions also have Chinese names: `值错误` (`ValueError`), `类型错误` (`TypeError`), `键错误` (`KeyError`), `索引错误` (`IndexError`), `属性错误` (`AttributeError`), `名称错误` (`NameError`), `零除错误` (`ZeroDivisionError`), `文件未找到错误` (`FileNotFoundError`), `导入错误` (`ImportError`), `运行时错误` (`RuntimeError`), `停止迭代` (`StopIteration`), `断言错误` (`AssertionError`).

The built-in names can also be used as ordinary names where a variable is expected, such as function parameters.

## Methods

| PyCN | Python | Description |
|------|--------|-------------|
| `列表.添加（元素）` | `list.append(element)` | Append one element |
| `列表.插入（索引，元素）` | `list.insert(index, element)` | Insert at an index |
| `列表.移除（元素）` | `list.remove(element)` | Remove the first match |
| `列表.弹出（）` / `列表.弹出（索引）` | `list.pop()` / `list.pop(index)` | Remove and return |
| `列表.清空（）` | `list.clear()` | Remove all elements |
| `列表.复制（）` | `list.copy()` | Shallow copy |
| `列表.计数（元素）` | `list.count(element)` | Count occurrences |
| `列表.扩展（其它列表）` | `list.extend(other)` | Extend with an iterable |
| `列表.索引（元素）` | `list.index(element)` | First index of an element |
| `列表.反转（）` | `list.reverse()` | Reverse in place |
| `列表.排序（）` | `list.sort()` | Sort in place |
| `字典.获取（键）` | `dict.get(key)` | Get a value |
| `字典.键（）` | `dict.keys()` | Keys |
| `字典.值（）` | `dict.values()` | Values |
| `字典.项（）` | `dict.items()` | Items |
| `字典.更新（其它）` | `dict.update(other)` | Update |
| `字典.设置默认（键，值）` | `dict.setdefault(key, value)` | Set a default |
| `字符串.分割（分隔符）` | `str.split(sep)` | Split |
| `字符串.连接（列表）` | `str.join(items)` | Join |
| `字符串.替换（旧，新）` | `str.replace(old, new)` | Replace |
| `字符串.去除空白（）` | `str.strip()` | Strip whitespace |
| `字符串.大写（）` / `字符串.小写（）` | `str.upper()` / `str.lower()` | Case conversion |
| `字符串.左去除（）` / `字符串.右去除（）` | `str.lstrip()` / `str.rstrip()` | Strip one side |
| `字符串.首字母大写（）` | `str.capitalize()` | Capitalize |
| `字符串.查找（子串）` | `str.find(sub)` | Find a substring |
| `字符串.开始于（前缀）` / `字符串.结束于（后缀）` | `str.startswith(prefix)` / `str.endswith(suffix)` | Prefix/suffix test |
| `字符串.格式化（…）` | `str.format(...)` | Format |
| `字符串.编码（）` / `字符串.解码（）` | `str.encode()` / `str.decode()` | Encode/decode |
| `字典.弹出（键）` / `字典.弹出项（）` | `dict.pop(key)` / `dict.popitem()` | Remove and return |
| `字典.清空（）` / `字典.复制（）` | `dict.clear()` / `dict.copy()` | Clear/copy |
| `集合.加入（元素）` | `set.add(element)` | Add one element |
| `集合.并集（其它）` | `set.union(other)` | Union |
| `集合.交集（其它）` | `set.intersection(other)` | Intersection |
| `集合.差集（其它）` | `set.difference(other)` | Difference |
| `集合.对称差（其它）` | `set.symmetric_difference(other)` | Symmetric difference |
| `集合.子集（其它）` / `集合.超集（其它）` | `set.issubset(other)` / `set.issuperset(other)` | Subset/superset |
| `集合.丢弃（元素）` | `set.discard(element)` | Discard |

`排序` maps to the `sorted` built-in when called directly, and to `.sort()` when used as an attribute; likewise `反向` is the `reversed` built-in and `.反转()` is `list.reverse()`. Because the receiver type is unknown, `添加` maps to `.append()` (lists); use `集合.加入()` for `set.add()`. Attribute names that are not in the table are passed through unchanged, so user-defined methods keep their names.

## Pattern matching

`匹配` / `情况` supports literals, captures, `_`, OR patterns (`|`), sequence patterns (`【】` / `()`), mapping patterns (`{键: 模式, **其余}`), class patterns (`类名(位置, 关键字=模式)`), `作为` captures, and `如果` guards.

```pycn
匹配 命令：
    情况 "开始" | "继续"：
        打印("运行")
    情况 【x, y】 如果 x 大于 y：
        打印("降序")
    情况 {"姓名": 名字, **其余}：
        打印(名字)
    情况 学生(姓名=名字)：
        打印(名字)
    情况 _：
        打印("未知")
```

## Magic methods

| PyCN | Python | PyCN | Python |
|------|--------|------|--------|
| `魔法初始化` | `__init__` | `魔法新建` | `__new__` |
| `魔法销毁` | `__del__` | `魔法字符串表示` | `__str__` |
| `魔法表达式` | `__repr__` | `魔法字节表示` | `__bytes__` |
| `魔法格式化` | `__format__` | `魔法等于` | `__eq__` |
| `魔法不等于` | `__ne__` | `魔法小于` | `__lt__` |
| `魔法小于等于` | `__le__` | `魔法大于` | `__gt__` |
| `魔法大于等于` | `__ge__` | `魔法哈希` | `__hash__` |
| `魔法布尔` | `__bool__` | `魔法属性获取` | `__getattr__` |
| `魔法属性设置` | `__setattr__` | `魔法属性删除` | `__delattr__` |
| `魔法属性获取项` | `__getitem__` | `魔法属性设置项` | `__setitem__` |
| `魔法属性删除项` | `__delitem__` | `魔法长度` | `__len__` |
| `魔法可迭代` | `__iter__` | `魔法迭代下一个` | `__next__` |
| `魔法反转` | `__reversed__` | `魔法包含` | `__contains__` |
| `魔法加` | `__add__` | `魔法减` | `__sub__` |
| `魔法乘` | `__mul__` | `魔法除` | `__truediv__` |
| `魔法地板除` | `__floordiv__` | `魔法取余` | `__mod__` |
| `魔法取幂` | `__pow__` | `魔法左移` | `__lshift__` |
| `魔法右移` | `__rshift__` | `魔法按位与` | `__and__` |
| `魔法按位或` | `__or__` | `魔法按位异或` | `__xor__` |
| `魔法取反` | `__invert__` | `魔法可调用` | `__call__` |
| `魔法进入` | `__enter__` | `魔法退出` | `__exit__` |
| `魔法拷贝` | `__copy__` | `魔法深拷贝` | `__deepcopy__` |
| `魔法名称` | `__name__` | `魔法索引` | `__index__` |
| `魔法整数` | `__int__` | `魔法小数` | `__float__` |
| `魔法绝对值` | `__abs__` | `魔法负` | `__neg__` |
| `魔法正` | `__pos__` | | |

## Current limitations

- `except*` and triple-quoted strings are not supported.
- `async` code is transpiled correctly, but PyCN does not create an event loop for you.
- `yield` and `await` are transpiled; the surrounding generator or async function follows Python's rules.
- Local `.pycn` modules are resolved by file name in the importing file's directory. Dotted local package hierarchies are parsed but not registered as importable packages by the in-memory loader.
