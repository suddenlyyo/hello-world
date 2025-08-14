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
   - 定义了 [hello_macro()](file:///d:/Rust/hello-world/crates/my_trait/src/lib.rs#L25-L25) 方法
   - 可以通过派生宏自动实现（参考 [my_macro](../my_macro/Cargo.toml) crate）

2. **Summary** - 摘要 trait 示例
   - 定义了 [summarize()](file:///d:/Rust/hello-world/crates/my_trait/src/lib.rs#L35-L35) 和 [summarize_author()](file:///d:/Rust/hello-world/crates/my_trait/src/lib.rs#L38-L40) 方法
   - 演示默认方法实现

3. **Draw** - 绘图 trait 示例
   - 定义了 [draw()](file:///d:/Rust/hello-world/crates/my_trait/src/lib.rs#L47-L47) 方法
   - 演示 trait 用于抽象行为

4. **示例结构体**
   - [NewsArticle](file:///d:/Rust/hello-world/crates/my_trait/src/lib.rs#L52-L57) - 新闻文章结构体
   - [Tweet](file:///d:/Rust/hello-world/crates/my_trait/src/lib.rs#L62-L67) - 推文结构体

## Trait 详解

### HelloMacro

一个简单的 trait，定义了一个 [hello_macro()](file:///d:/Rust/hello-world/crates/my_trait/src/lib.rs#L25-L25) 方法：

```rust
pub trait HelloMacro {
    fn hello_macro();
}
```

这个 trait 可以通过自定义派生宏（在 [my_macro](../my_macro/Cargo.toml) crate 中定义的 `HelloMacroDerive`）自动生成实现。

### Summary

摘要 trait，演示了默认方法实现：

```rust
pub trait Summary {
    fn summarize(&self) -> String;
    
    /// 提供默认实现的 trait 方法
    fn summarize_author(&self) -> String {
        format!("(Read more from {}...)", self.summarize())
    }
}
```

### Draw

绘图 trait，用于抽象绘图行为：

```rust
pub trait Draw {
    fn draw(&self);
}
```

## 使用方法

在其他项目中使用这些 trait：

1. 在 `Cargo.toml` 中添加依赖：

```toml
[dependencies]
my_trait = { path = "../my_trait" }
```

2. 在代码中导入并使用 trait：

```rust
use my_trait::{Summary, NewsArticle, Tweet};

fn main() {
    let article = NewsArticle {
        headline: String::from("Penguins win the Stanley Cup Championship!"),
        location: String::from("Pittsburgh, PA, USA"),
        author: String::from("Iceburgh"),
        content: String::from("The Pittsburgh Penguins once again are the best hockey team in the NHL."),
    };

    let tweet = Tweet {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know, people"),
        reply: false,
        retweet: false,
    };

    println!("1 new article: {}", article.summarize());
    println!("1 new tweet: {}", tweet.summarize());
}
```

或者使用派生宏自动实现 HelloMacro：

```rust
use my_trait::HelloMacro;
use my_macro::HelloMacroDerive;

#[derive(HelloMacroDerive)]
struct MyStruct;

fn main() {
    MyStruct::hello_macro();
}
```

## 运行测试

```bash
# 运行 trait 测试
cargo test
```

## Trait 最佳实践

1. **明确接口** - trait 应该定义清晰、专注的接口
2. **文档注释** - 为 trait 和方法添加详细的文档说明
3. **默认实现** - 适当提供默认方法实现以提高易用性
4. **关联类型** - 使用关联类型提高 trait 的灵活性
5. **泛型约束** - 通过 trait bounds 实现泛型约束