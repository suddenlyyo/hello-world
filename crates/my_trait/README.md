# My Trait

这是一个 Rust trait crate 示例，用于演示 trait 的定义和使用。

## 目录结构

```
src/
└── lib.rs        # trait 定义的主入口文件
```

## 文件说明

### [lib.rs](src/lib.rs)

Trait 定义的主入口文件，包含示例 trait：

1. **HelloMacro** - 简单的 trait 示例
   - 定义了 [hello_macro()](src/lib.rs) 方法
   - 可以通过派生宏自动实现（参考 [my_macro](../my_macro/Cargo.toml) crate）

## Trait 详解

### HelloMacro

一个简单的 trait，定义了一个 [hello_macro()](src/lib.rs) 方法：

```rust
pub trait HelloMacro {
    fn hello_macro();
}
```

这个 trait 可以通过自定义派生宏（在 [my_macro](../my_macro/Cargo.toml) crate 中定义的 `HelloMacroDerive`）自动生成实现。

## 使用方法

在其他项目中使用这个 trait：

1. 在 `Cargo.toml` 中添加依赖：

```toml
[dependencies]
my_trait = { path = "../my_trait" }
```

2. 在代码中导入并使用 trait：

```rust
use my_trait::HelloMacro;

struct MyStruct;

impl HelloMacro for MyStruct {
    fn hello_macro() {
        println!("Hello, Macro! My name is MyStruct");
    }
}

fn main() {
    MyStruct::hello_macro();
}
```

或者使用派生宏自动实现：

```rust
use my_trait::HelloMacro;
use my_macro::HelloMacroDerive;

#[derive(HelloMacroDerive)]
struct MyStruct;

fn main() {
    MyStruct::hello_macro();
}
```

## Trait 最佳实践

1. **明确接口** - trait 应该定义清晰、专注的接口
2. **文档注释** - 为 trait 和方法添加详细的文档说明
3. **默认实现** - 适当提供默认方法实现以提高易用性
4. **关联类型** - 使用关联类型提高 trait 的灵活性
5. **泛型约束** - 通过 trait bounds 实现泛型约束