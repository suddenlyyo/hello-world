# My Macro

这是一个 Rust 宏 crate 示例，用于演示不同类型的宏定义和使用。

## 目录结构

```
src/
├── lib.rs        # 宏定义的主入口文件
└── (其他宏模块)

tests/
└── integration_test.rs  # 宏的集成测试文件
```

## 文件说明

### [lib.rs](src/lib.rs)

宏定义的主入口文件，包含三种类型的宏示例：

1. **派生宏 (Derive Macros)**
   - `HelloMacroDerive` - 为类型自动实现 [HelloMacro](src/lib.rs#L25-L25) trait
   - 使用场景：自动为结构体/枚举实现 trait，减少样板代码

2. **属性宏 (Attribute Macros)**
   - [my_test](src/lib.rs#L51-L84) - 类似于 `#[test]` 的自定义测试属性宏
   - 使用场景：修改或扩展被标记项的行为，如添加前置/后置处理逻辑

3. **函数式宏 (Function-like Macros)**
   - [say_hello](src/lib.rs#L89-L101) - 简单的函数式宏示例
   - 使用场景：类似函数调用的代码生成

### [integration_test.rs](tests/integration_test.rs)

宏的集成测试文件：

- 测试派生宏的正确性
- 测试属性宏的功能
- 测试函数式宏的输出

## 宏类型详解

### 派生宏 (Derive Macros)

通过 `#[proc_macro_derive(YourMacro)]` 定义，使用时通过 `#[derive(YourMacro)]` 应用到结构体或枚举上。

典型用例：
- 实现常用 trait：如 Debug、Clone、Serialize（serde 库）等
- 自定义派生逻辑：为结构体/枚举生成领域特定代码
- 标记 trait：通过派生宏添加元信息

### 属性宏 (Attribute Macros)

通过 `#[proc_macro_attribute]` 定义，使用时通过 `#[your_attr(...)]` 应用到函数、结构体等项上。

典型用例：
- Web 框架路由：如 Rocket 的 `#[get("/")]` 将函数转换为请求处理器
- 测试框架：如 `#[test]` 或 `#[tokio::test]` 标记测试函数
- 代码转换：生成 AOP 风格代码（如日志、性能监控）

### 函数式宏 (Function-like Macros)

通过 `#[proc_macro]` 定义，使用时通过 `your_macro!(...)` 调用。

典型用例：
- 复杂代码模板：生成重复模式（如 vec![...] 初始化向量）
- 嵌入式 SQL：如 sql!("SELECT * FROM table") 在编译时验证 SQL
- 编译时计算：基于输入生成常量表达式

## 使用方法

在其他项目中使用这些宏：

1. 在 `Cargo.toml` 中添加依赖：

```toml
[dependencies]
my_macro = { path = "../my_macro" }
```

2. 在代码中导入并使用宏：

```rust
use my_macro::{HelloMacroDerive, my_test, say_hello};

#[derive(HelloMacroDerive)]
struct MyStruct;

#[my_test]
fn test_function() {
    // 测试逻辑
}

fn main() {
    MyStruct::hello_macro();
    say_hello!();
}
```

## 运行测试

```bash
# 运行宏测试
cargo test

# 运行特定测试
cargo test test_derive_macro
cargo test test_attribute_macro
cargo test test_function_like_macro
```