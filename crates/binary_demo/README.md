# Binary Demo

这是一个可执行的 Rust 程序示例，用于演示 Rust 语言的各种核心概念和特性。该项目按照功能分类组织代码，便于学习和理解 Rust 的各个方面。

## 目录结构

```
src/
├── main.rs           # 程序入口点
├── basic/            # 基础概念模块 (17 files)
├── data_structures/  # 数据结构模块 (7 files)
├── flow_control/     # 流程控制模块 (4 files)
├── error_handling/   # 错误处理模块 (5 files)
└── advanced/         # 高级概念模块 (3 files)
```

## 模块说明

按照推荐的学习顺序：

1. **基础概念模块 (basic/) - 17个文件**

   包含 Rust 语言的基础概念和类型：

   1. [variable_bindings.rs](src/basic/variable_bindings.rs) - 变量绑定示例，包括 mut、模式匹配等
   2. [scalar.rs](src/basic/scalar.rs) - 标量类型示例，包括整数、浮点数、布尔值和字符
   3. [tuple.rs](src/basic/tuple.rs) - 元组使用示例
   4. [array.rs](src/basic/array.rs) - 数组相关操作和示例
   5. [enum.rs](src/basic/enum.rs) - 枚举类型使用，包括 Option 枚举
   6. [struct.rs](src/data_structures/struct.rs) - 结构体使用示例
   7. [traits.rs](src/basic/traits.rs) - trait 使用示例
   8. [conversion.rs](src/basic/conversion.rs) - 类型转换示例，包括 From/Into/TryFrom/TryInto trait
   9. [modules.rs](src/basic/modules.rs) - 模块系统示例，包括可见性控制和 pub use
   10. [scoping_rules.rs](src/basic/scoping_rules.rs) - 作用域规则示例
   11. [iterators.rs](src/basic/iterators.rs) - 迭代器使用示例
   12. [generics.rs](src/basic/generics.rs) - 泛型编程示例
   13. [testing.rs](src/basic/testing.rs) - 测试相关概念示例
   14. [unsafe_operations.rs](src/basic/unsafe_operations.rs) - 不安全操作示例
   15. [raw_identifiers.rs](src/basic/raw_identifiers.rs) - 原始标识符使用
   16. [attributes.rs](src/basic/attributes.rs) - 属性使用示例，如条件编译、文档属性等

2. **数据结构模块 (data_structures/) - 7个文件**

   演示 Rust 中常用的数据结构：

   1. [vec.rs](src/data_structures/vec.rs) - 向量 (Vec) 使用示例
   2. [string.rs](src/data_structures/string.rs) - 字符串操作示例
   3. [hash_map.rs](src/data_structures/hash_map.rs) - 哈希映射 (HashMap) 使用示例
   4. [hash_set.rs](src/data_structures/hash_set.rs) - 哈希集合 (HashSet) 使用示例
   5. [std_types.rs](src/data_structures/std_types.rs) - 标准库类型 (Standard Library Types) ——智能指针
   6. [mod.rs](src/data_structures/mod.rs) - 数据结构模块声明

3. **流程控制模块 (flow_control/) - 4个文件**

   演示 Rust 中的流程控制结构：

   1. [condition.rs](src/flow_control/condition.rs) - 条件控制语句 (if/else)
   2. [loop.rs](src/flow_control/loop.rs) - 循环控制语句 (loop/while/for)
   3. [pattern_match.rs](src/flow_control/pattern_match.rs) - 模式匹配示例，包括 match/if let/while let
   4. [mod.rs](src/flow_control/mod.rs) - 流程控制模块声明

4. **错误处理模块 (error_handling/) - 5个文件**

   演示 Rust 的错误处理机制：

   1. [option.rs](src/error_handling/option.rs) - Option 类型使用示例
   2. [result.rs](src/error_handling/result.rs) - Result 类型使用示例
   3. [panic.rs](src/error_handling/panic.rs) - Panic 处理示例
   4. [std_errors.rs](src/error_handling/std_errors.rs) - 标准库错误处理示例
   5. [mod.rs](src/error_handling/mod.rs) - 错误处理模块声明

5. **并发编程模块 (concurrency/) - 4个文件**

   演示 Rust 的并发编程概念：

   1. [threads.rs](src/concurrency/threads.rs) - 线程使用示例
   2. [message_passing.rs](src/concurrency/message_passing.rs) - 消息传递示例
   3. [shared_state.rs](src/concurrency/shared_state.rs) - 共享状态示例
   4. [send_sync.rs](src/concurrency/send_sync.rs) - Send和Sync trait示例

6. **兼容性模块 (compatibility/) - 2个文件**

   演示 Rust 的兼容性相关功能：

   1. [compatibility.rs](src/compatibility/compatibility.rs) - 版本兼容性处理示例
   2. [meta.rs](src/compatibility/meta.rs) - 元数据处理示例

7. **高级概念模块 (advanced/) - 3个文件**

   演示 Rust 的高级概念：

   1. [closures.rs](src/advanced/closures.rs) - 闭包使用示例
   2. [lifetimes.rs](src/advanced/lifetimes.rs) - 生命周期示例
   3. [declarative_macros.rs](src/advanced/declarative_macros.rs) - 声明宏示例

## 学习建议

建议按照以下顺序学习 Rust 概念：

1. **基础语法** - 从变量绑定、标量类型、复合类型开始
2. **控制结构** - 学习条件语句、循环和模式匹配
3. **数据结构** - 掌握结构体、枚举、集合类型
4. **错误处理** - 理解 Option 和 Result 类型
5. **所有权系统** - 学习借用、生命周期等核心概念
6. **抽象机制** - 掌握 trait 和泛型
7. **并发编程** - 理解 Rust 的并发模型
8. **高级特性** - 学习闭包、宏等高级功能

## 运行测试

```bash
# 运行所有测试
cargo test

# 运行特定模块的测试
cargo test basic
cargo test data_structures
cargo test flow_control
cargo test error_handling
cargo test concurrency
cargo test compatibility
cargo test advanced
```