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

### binary_demo

包含 Rust 语言核心概念的示例代码，按功能分类组织：

#### 基础概念模块 (basic)
- [array.rs](crates/binary_demo/src/basic/array.rs) - 数组相关操作
- [attributes.rs](crates/binary_demo/src/basic/attributes.rs) - 属性使用示例
- [conversion.rs](crates/binary_demo/src/basic/conversion.rs) - 类型转换示例
- [enum.rs](crates/binary_demo/src/basic/enum.rs) - 枚举类型使用
- [generics.rs](crates/binary_demo/src/basic/generics.rs) - 泛型编程示例
- [iterators.rs](crates/binary_demo/src/basic/iterators.rs) - 迭代器使用示例
- [raw_identifiers.rs](crates/binary_demo/src/basic/raw_identifiers.rs) - 原始标识符使用
- [scalar.rs](crates/binary_demo/src/basic/scalar.rs) - 标量类型示例
- [scoping_rules.rs](crates/binary_demo/src/basic/scoping_rules.rs) - 作用域规则
- [traits.rs](crates/binary_demo/src/basic/traits.rs) - trait 使用示例
- [tuple.rs](crates/binary_demo/src/basic/tuple.rs) - 元组使用示例
- [variable_bindings.rs](crates/binary_demo/src/basic/variable_bindings.rs) - 变量绑定示例

#### 数据结构模块 (data_structures)
- [hash_map.rs](crates/binary_demo/src/data_structures/hash_map.rs) - 哈希映射使用
- [hash_set.rs](crates/binary_demo/src/data_structures/hash_set.rs) - 哈希集合使用
- [std_types.rs](crates/binary_demo/src/data_structures/std_types.rs) - 标准类型使用
- [string.rs](crates/binary_demo/src/data_structures/string.rs) - 字符串操作
- [struct.rs](crates/binary_demo/src/data_structures/struct.rs) - 结构体使用
- [vec.rs](crates/binary_demo/src/data_structures/vec.rs) - 向量使用

#### 流程控制模块 (flow_control)
- [condition.rs](crates/binary_demo/src/flow_control/condition.rs) - 条件控制语句
- [loop.rs](crates/binary_demo/src/flow_control/loop.rs) - 循环控制语句
- [pattern_match.rs](crates/binary_demo/src/flow_control/pattern_match.rs) - 模式匹配示例

#### 错误处理模块 (error_handling)
- [option.rs](crates/binary_demo/src/error_handling/option.rs) - Option 类型使用
- [panic.rs](crates/binary_demo/src/error_handling/panic.rs) - Panic 处理
- [result.rs](crates/binary_demo/src/error_handling/result.rs) - Result 类型使用

#### 高级概念模块 (advanced)
- [closures.rs](crates/binary_demo/src/advanced/closures.rs) - 闭包使用示例
- [declarative_macros.rs](crates/binary_demo/src/advanced/declarative_macros.rs) - 声明宏示例
- [lifetimes.rs](crates/binary_demo/src/advanced/lifetimes.rs) - 生命周期示例

### future_demo

异步编程示例，展示 Future 和 Stream 的使用。

### library_demo

可复用的库功能示例。

### my_macro

自定义宏定义示例。

### my_trait

trait 定义示例。

## 运行示例

```bash
# 运行 binary_demo 中的测试
cargo test -p binary_demo

# 运行特定模块的测试
cargo test -p binary_demo basic

# 运行 future_demo
cargo run -p future_demo
```

## 学习建议

1. 从 basic 模块开始，了解 Rust 的基础概念
2. 学习数据结构模块，掌握常用数据结构的使用
3. 理解流程控制和错误处理机制
4. 进阶学习高级概念如闭包、宏和生命周期
5. 了解异步编程和 trait 系统