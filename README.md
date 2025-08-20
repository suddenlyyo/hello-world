# Rust 学习示例项目

这是一个多 crate 的 Rust 工作区示例项目，旨在演示 Rust 语言的各种特性和概念。项目按照 Rust 核心概念进行分类组织，便于学习和理解。

## 项目结构

```
hello-world/
├── crates/
│   ├── binary_demo/     # 可执行程序示例
│   ├── future_demo/     # 异步编程示例
│   ├── library_demo/    # 库 crate 示例
│   ├── my_macro/        # 自定义宏示例
│   └── my_trait/        # trait 定义示例
├── Cargo.toml           # 工作区配置文件
└── rustfmt.toml         # 代码格式化配置
```

## Crates 说明

按照推荐的学习顺序：

### 1. binary_demo

包含 Rust 语言核心概念的示例代码，按功能分类组织：

#### 基础概念模块 (basic)
1. [variable_bindings.rs](crates/binary_demo/src/basic/variable_bindings.rs) - 变量绑定示例
2. [scalar.rs](crates/binary_demo/src/basic/scalar.rs) - 标量类型示例
3. [tuple.rs](crates/binary_demo/src/basic/tuple.rs) - 元组使用示例
4. [array.rs](crates/binary_demo/src/basic/array.rs) - 数组相关操作
5. [enum.rs](crates/binary_demo/src/basic/enum.rs) - 枚举类型使用
6. [struct.rs](crates/binary_demo/src/data_structures/struct.rs) - 结构体使用
7. [traits.rs](crates/binary_demo/src/basic/traits.rs) - trait 使用示例
8. [conversion.rs](crates/binary_demo/src/basic/conversion.rs) - 类型转换示例
9. [modules.rs](crates/binary_demo/src/basic/modules.rs) - 模块使用示例
10. [scoping_rules.rs](crates/binary_demo/src/basic/scoping_rules.rs) - 作用域规则
11. [iterators.rs](crates/binary_demo/src/basic/iterators.rs) - 迭代器使用示例
12. [generics.rs](crates/binary_demo/src/basic/generics.rs) - 泛型编程示例
13. [testing.rs](crates/binary_demo/src/basic/testing.rs) - 测试相关概念
14. [unsafe_operations.rs](crates/binary_demo/src/basic/unsafe_operations.rs) - 不安全操作
15. [raw_identifiers.rs](crates/binary_demo/src/basic/raw_identifiers.rs) - 原始标识符使用
16. [attributes.rs](crates/binary_demo/src/basic/attributes.rs) - 属性使用示例

#### 数据结构模块 (data_structures)
1. [vec.rs](crates/binary_demo/src/data_structures/vec.rs) - 向量使用
2. [string.rs](crates/binary_demo/src/data_structures/string.rs) - 字符串操作
3. [hash_map.rs](crates/binary_demo/src/data_structures/hash_map.rs) - 哈希映射使用
4. [hash_set.rs](crates/binary_demo/src/data_structures/hash_set.rs) - 哈希集合使用
5. [std_types.rs](crates/binary_demo/src/data_structures/std_types.rs) - 标准类型使用

#### 流程控制模块 (flow_control)
1. [condition.rs](crates/binary_demo/src/flow_control/condition.rs) - 条件控制语句
2. [loop.rs](crates/binary_demo/src/flow_control/loop.rs) - 循环控制语句
3. [pattern_match.rs](crates/binary_demo/src/flow_control/pattern_match.rs) - 模式匹配示例

#### 错误处理模块 (error_handling)
1. [option.rs](crates/binary_demo/src/error_handling/option.rs) - Option 类型使用
2. [result.rs](crates/binary_demo/src/error_handling/result.rs) - Result 类型使用
3. [panic.rs](crates/binary_demo/src/error_handling/panic.rs) - Panic 处理
4. [std_errors.rs](crates/binary_demo/src/error_handling/std_errors.rs) - 标准库错误处理

#### 并发编程模块 (concurrency)
1. [threads.rs](crates/binary_demo/src/concurrency/threads.rs) - 线程使用示例
2. [message_passing.rs](crates/binary_demo/src/concurrency/message_passing.rs) - 消息传递示例
3. [shared_state.rs](crates/binary_demo/src/concurrency/shared_state.rs) - 共享状态示例
4. [send_sync.rs](crates/binary_demo/src/concurrency/send_sync.rs) - Send和Sync trait示例

#### 兼容性模块 (compatibility)
1. [compatibility.rs](crates/binary_demo/src/compatibility/compatibility.rs) - 版本兼容性处理示例
2. [meta.rs](crates/binary_demo/src/compatibility/meta.rs) - 元数据处理示例

#### 高级概念模块 (advanced)
1. [closures.rs](crates/binary_demo/src/advanced/closures.rs) - 闭包使用示例
2. [lifetimes.rs](crates/binary_demo/src/advanced/lifetimes.rs) - 生命周期示例
3. [declarative_macros.rs](crates/binary_demo/src/advanced/declarative_macros.rs) - 声明宏示例

### 2. my_trait

trait 定义示例。

### 3. my_macro

自定义宏定义示例。

### 4. library_demo

可复用的库功能示例。

### 5. future_demo

异步编程示例，展示 Future 和 Stream 的使用。

## 学习路径建议

建议按照以下顺序学习 Rust 概念：

1. **基础语法** - 从变量绑定、标量类型、复合类型开始
2. **控制结构** - 学习条件语句、循环和模式匹配
3. **数据结构** - 掌握结构体、枚举、集合类型
4. **错误处理** - 理解 Option 和 Result 类型
5. **所有权系统** - 学习借用、生命周期等核心概念
6. **抽象机制** - 掌握 trait 和泛型
7. **并发编程** - 理解 Rust 的并发模型
8. **高级特性** - 学习闭包、宏等高级功能

## 运行示例

```bash
# 运行 binary_demo 中的测试
cargo test -p binary_demo

# 运行特定模块的测试
cargo test -p binary_demo basic

# 运行 future_demo
cargo run -p future_demo