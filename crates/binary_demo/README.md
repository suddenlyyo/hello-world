# Binary Demo

这是一个可执行的 Rust 程序示例，用于演示 Rust 语言的各种核心概念和特性。该项目按照功能分类组织代码，便于学习和理解 Rust 的各个方面。

## 目录结构

```
src/
├── main.rs           # 程序入口点
├── basic/            # 基础概念模块 (17 files)
├── data_structures/  # 数据结构模块 (7 files)
├── flow_control/     # 流程控制模块 (4 files)
├── error_handling/   # 错误处理模块 (4 files)
└── advanced/         # 高级概念模块 (3 files)
```

## 模块说明

### 基础概念模块 (basic/) - 17个文件

包含 Rust 语言的基础概念和类型：

- [array.rs](src/basic/array.rs) - 数组相关操作和示例
- [attributes.rs](src/basic/attributes.rs) - 属性使用示例，如条件编译、文档属性等
- [conversion.rs](src/basic/conversion.rs) - 类型转换示例，包括 From/Into/TryFrom/TryInto trait
- [enum.rs](src/basic/enum.rs) - 枚举类型使用，包括 Option 枚举
- [generics.rs](src/basic/generics.rs) - 泛型编程示例
- [iterators.rs](src/basic/iterators.rs) - 迭代器使用示例
- [modules.rs](src/basic/modules.rs) - 模块系统示例，包括可见性控制和 pub use
- [raw_identifiers.rs](src/basic/raw_identifiers.rs) - 原始标识符使用
- [scalar.rs](src/basic/scalar.rs) - 标量类型示例，包括整数、浮点数、布尔值和字符
- [scoping_rules.rs](src/basic/scoping_rules.rs) - 作用域规则示例
- [traits.rs](src/basic/traits.rs) - trait 使用示例
- [tuple.rs](src/basic/tuple.rs) - 元组使用示例
- [variable_bindings.rs](src/basic/variable_bindings.rs) - 变量绑定示例，包括 mut、模式匹配等
- [testing.rs](src/basic/testing.rs) - 测试相关概念示例
- [unsafe_operations.rs](src/basic/unsafe_operations.rs) - 不安全操作示例
- [compatibility.rs](src/basic/compatibility.rs) - 兼容性处理示例
- [meta.rs](src/basic/meta.rs) - 元数据处理示例

### 数据结构模块 (data_structures/) - 7个文件

演示 Rust 中常用的数据结构：

- [hash_map.rs](src/data_structures/hash_map.rs) - 哈希映射 (HashMap) 使用示例
- [hash_set.rs](src/data_structures/hash_set.rs) - 哈希集合 (HashSet) 使用示例
- [mod.rs](src/data_structures/mod.rs) - 数据结构模块声明
- [std_types.rs](src/data_structures/std_types.rs) - 标准类型使用示例
- [string.rs](src/data_structures/string.rs) - 字符串操作示例
- [struct.rs](src/data_structures/struct.rs) - 结构体使用示例
- [vec.rs](src/data_structures/vec.rs) - 向量 (Vec) 使用示例

### 流程控制模块 (flow_control/) - 4个文件

演示 Rust 中的流程控制结构：

- [condition.rs](src/flow_control/condition.rs) - 条件控制语句 (if/else)
- [loop.rs](src/flow_control/loop.rs) - 循环控制语句 (loop/while/for)
- [mod.rs](src/flow_control/mod.rs) - 流程控制模块声明
- [pattern_match.rs](src/flow_control/pattern_match.rs) - 模式匹配示例，包括 match/if let/while let

### 错误处理模块 (error_handling/) - 4个文件

演示 Rust 的错误处理机制：

- [mod.rs](src/error_handling/mod.rs) - 错误处理模块声明
- [option.rs](src/error_handling/option.rs) - Option 类型使用示例
- [panic.rs](src/error_handling/panic.rs) - Panic 处理示例
- [result.rs](src/error_handling/result.rs) - Result 类型使用示例

### 高级概念模块 (advanced/) - 3个文件

演示 Rust 的高级概念：

- [closures.rs](src/advanced/closures.rs) - 闭包使用示例
- [declarative_macros.rs](src/advanced/declarative_macros.rs) - 声明宏示例
- [lifetimes.rs](src/advanced/lifetimes.rs) - 生命周期示例

## 运行测试

```bash
# 运行所有测试
cargo test

# 运行特定模块的测试
cargo test basic
cargo test data_structures
cargo test flow_control
cargo test error_handling
cargo test advanced
```