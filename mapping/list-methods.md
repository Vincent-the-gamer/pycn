# Pycn method mapping / Pycn 方法中文映射

## List / 列表

- `list.append(element)` => `列表.添加（元素）`
- `list.insert(index, element)` => `列表.插入（索引，元素）`
- `list.remove(element)` => `列表.移除（元素）`
- `list.pop()` / `list.pop(index)` => `列表.弹出（）` / `列表.弹出（索引）`
- `list.clear()` => `列表.清空（）`
- `list.copy()` => `列表.复制（）`
- `list.count(element)` => `列表.计数（元素）`
- `list.extend(other)` => `列表.扩展（其它列表）`
- `list.index(element)` => `列表.索引（元素）`
- `list.reverse()` => `列表.反转（）`
- `list.sort()` => `列表.排序（）`

## Dict / 字典

- `dict.get(key)` => `字典.获取（键）`
- `dict.keys()` => `字典.键（）`
- `dict.values()` => `字典.值（）`
- `dict.items()` => `字典.项（）`
- `dict.update(other)` => `字典.更新（其它）`
- `dict.setdefault(key, value)` => `字典.设置默认（键，值）`
- `dict.pop(key)` => `字典.弹出（键）`
- `dict.popitem()` => `字典.弹出项（）`
- `dict.clear()` => `字典.清空（）`
- `dict.copy()` => `字典.复制（）`

## String / 字符串

- `str.split(sep)` => `字符串.分割（分隔符）`
- `str.join(items)` => `字符串.连接（列表）`
- `str.replace(old, new)` => `字符串.替换（旧，新）`
- `str.strip()` => `字符串.去除空白（）`
- `str.lstrip()` => `字符串.左去除（）`
- `str.rstrip()` => `字符串.右去除（）`
- `str.upper()` => `字符串.大写（）`
- `str.lower()` => `字符串.小写（）`
- `str.capitalize()` => `字符串.首字母大写（）`
- `str.find(sub)` => `字符串.查找（子串）`
- `str.startswith(prefix)` => `字符串.开始于（前缀）`
- `str.endswith(suffix)` => `字符串.结束于（后缀）`
- `str.format(...)` => `字符串.格式化（...）`
- `str.encode()` => `字符串.编码（）`
- `str.decode()` => `字符串.解码（）`

## Set / 集合

- `set.add(element)` => `集合.加入（元素）`
- `set.remove(element)` / `set.discard(element)` => `集合.移除（元素）` / `集合.丢弃（元素）`
- `set.union(other)` => `集合.并集（其它）`
- `set.intersection(other)` => `集合.交集（其它）`
- `set.difference(other)` => `集合.差集（其它）`
- `set.symmetric_difference(other)` => `集合.对称差（其它）`
- `set.issubset(other)` => `集合.子集（其它）`
- `set.issuperset(other)` => `集合.超集（其它）`

# Methods instruction / 方法说明

| 中文名称 | Method Name | 说明 | 示例 |
|---------|----------|------|------|
| 添加 / 加入 | append / add | 添加一个元素 | `列表.添加(元素)` / `集合.加入(元素)` |
| 插入 | insert | 在指定位置插入元素 | `列表.插入(索引, 元素)` |
| 移除 | remove | 移除第一个匹配的元素 | `列表.移除(元素)` |
| 弹出 | pop | 移除并返回指定位置的元素 | `列表.弹出()` / `列表.弹出(索引)` |
| 清空 | clear | 清空容器 | `列表.清空()` |
| 复制 | copy | 返回浅拷贝 | `新列表 赋值为 列表.复制()` |
| 计数 | count | 返回元素出现次数 | `列表.计数(元素)` |
| 扩展 | extend | 用另一个可迭代对象扩展列表 | `列表.扩展(其他列表)` |
| 索引 | index | 返回元素第一次出现的索引 | `列表.索引(元素)` |
| 反转 | reverse | 就地反转列表 | `列表.反转()` |
| 排序 | sort | 就地排序列表 | `列表.排序()` |

## Use cases / 使用示例

- [列表方法测试](../examples/列表方法测试.pycn)
