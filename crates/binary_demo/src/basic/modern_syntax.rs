//! 现代语法（Modern Syntax）—— Rust 1.75~1.90 稳定的语言新特性
//!
//! 本模块演示近年 Rust 版本稳定的重要语法特性：
//!
//! | 特性 | 稳定版本 | 说明 |
//! |------|---------|------|
//! | let chains（let 链） | 1.88（仅 2024 edition） | `if let A && let B && 条件` 消除嵌套 |
//! | let-else | 1.65 | `let Some(x) = y else { return }` 提前返回 |
//! | async 闭包 | 1.85 | `async |x| {}` 直接定义异步闭包 |
//! | trait upcasting | 1.88 | `dyn SubTrait` 转型为 `dyn SuperTrait` |
//! | const 泛型推断 `_` | 1.89 | `[false; _]` 从上下文推断长度 |
//! | format 字符串内联捕获 | 1.58 | `{x}` 直接捕获变量 |
//!
//! 注意：let chains 依赖 edition 2024 的 if let 临时值作用域调整
//! （temporary if let rescoping），因此仅在 2024 及以后版本可用。

use std::future::Future;
use std::pin::Pin;

// ============================================================
// 1. let chains（Rust 1.88，edition 2024 专属）
// ============================================================

/// 嵌套枚举：传统写法需要多层 if let 嵌套
#[derive(Debug)]
pub enum ReleaseChannel {
    Stable(Version),
    Nightly,
}

#[derive(Debug)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
}

fn get_release() -> Option<ReleaseChannel> {
    Some(ReleaseChannel::Stable(Version { major: 1, minor: 88 }))
}

/// let chains：一个 if 中用 && 串联多个 let 模式与布尔条件
///
/// 对比传统三层嵌套写法：
/// ```ignore
/// if let Some(channel) = get_release() {
///     if let ReleaseChannel::Stable(v) = channel {
///         if v.major == 1 && v.minor == 88 { ... }
///     }
/// }
/// ```
pub fn let_chains_example() {
    // let 链：扁平化条件，可读性大幅提升
    if let Some(channel) = get_release()
        && let ReleaseChannel::Stable(v) = channel
        && v.major == 1
        && v.minor == 88
    {
        println!("let chains: 命中 Rust 1.88 稳定版");
    }

    // let 链中的临时值作用域：整个 if 表达式结束后才 drop
    // 这是 edition 2024 的行为调整，let chains 依赖此语义
    let text = String::from("hello");
    if let Some(first) = text.chars().next()
        && first.is_alphabetic()
    {
        println!("let chains: 首字符 {first} 是字母");
    }
}

// ============================================================
// 2. let-else（Rust 1.65）
// ============================================================

/// let-else：模式不匹配时走 else 分支提前返回
///
/// 适合"卫语句"风格：失败路径集中处理，成功路径无缩进
pub fn let_else_example() -> Option<i32> {
    let config: Option<String> = Some("42".to_string());

    // 传统写法：match 或嵌套 if let
    // let-else 写法：不匹配则必须发散（return/break/continue/panic）
    let Some(value_str) = config else {
        println!("let-else: 配置缺失，走默认路径");
        return None;
    };

    let Ok(parsed) = value_str.parse::<i32>() else {
        println!("let-else: 解析失败 {value_str}");
        return None;
    };

    // 成功路径：零额外缩进
    Some(parsed * 2)
}

// ============================================================
// 3. async 闭包（Rust 1.85）
// ============================================================

/// async 闭包：`async |参数| {}` 语法
///
/// 对比 1.85 之前的写法：`|x| async move {}`（返回 Future 的普通闭包）
pub async fn async_closure_example() {
    // 新语法：async 闭包，参数直接在闭包内 await 使用
    let async_add = async |a: i32, b: i32| a + b;
    let sum = async_add(1, 2).await;
    println!("async 闭包: 1 + 2 = {sum}");

    // async 闭包的独特能力：多次调用共享捕获环境（按引用捕获）
    let base = 100;
    let async_offset = async |x: i32| x + base;
    let r1 = async_offset(1).await;
    let r2 = async_offset(2).await;
    println!("async 闭包: {r1}, {r2}");

    // 旧写法对照：返回 async 块的普通闭包（每次调用都转移所有权，需 move + Copy）
    let old_style = |x: i32| async move { x + base };
    let r3 = old_style(1).await;
    println!("旧写法闭包: {r3}");
}

// ============================================================
// 4. trait upcasting（Rust 1.88）
// ============================================================

/// 基础 trait
pub trait Animal {
    fn name(&self) -> String;
}

/// 子 trait：继承 Animal
pub trait Dog: Animal {
    fn bark(&self) -> String;
}

struct Shiba;

impl Animal for Shiba {
    fn name(&self) -> String {
        "柴犬".to_string()
    }
}

impl Dog for Shiba {
    fn bark(&self) -> String {
        "汪汪".to_string()
    }
}

/// trait upcasting：`dyn Dog` 向上转型为 `dyn Animal`
///
/// 1.88 之前必须手动实现 `AsRef<dyn Animal>` 或包装方法
pub fn trait_upcasting_example() {
    let dog: Box<dyn Dog> = Box::new(Shiba);
    println!("Dog 方法: {} 说 {}", dog.name(), dog.bark());

    // 向上转型：dyn Dog -> dyn Animal
    let animal: Box<dyn Animal> = dog;
    println!("upcast 后 Animal 方法: {}", animal.name());
}

// ============================================================
// 5. const 泛型推断 `_`（Rust 1.89）
// ============================================================

/// const 泛型参数推断：`_` 从上下文推断长度
pub fn const_generic_inference_example() {
    // 函数签名声明 const LEN，函数体内用 _ 推断
    fn all_false<const LEN: usize>() -> [bool; LEN] {
        [false; _] // _ 推断为 LEN
    }

    let flags: [bool; 3] = all_false::<3>();
    println!("const 泛型推断: {flags:?}");

    // 注意：_ 不能出现在函数签名或常量声明中（仅函数体内）
    // pub const ALL_FALSE: [bool; _] = all_false::<10>(); // 编译错误
}

// ============================================================
// 6. format 字符串内联捕获（Rust 1.58，日常最常用）
// ============================================================

pub fn format_capture_example() {
    let name = "Rust";
    let version = 1.97;

    // 内联捕获：变量名直接放入 {}，无需位置参数
    println!("{name} {version} 支持内联捕获");

    // 支持表达式和格式说明符
    let list = vec![1, 2, 3];
    println!("调试格式: {list:?}");
    println!("二进制格式: {:b}", 5);
    let ptr = &list;
    println!("指针地址: {ptr:p}");

    // 与旧写法对照
    println!("{} {}", name, version); // 1.58 之前的写法
}

// ============================================================
// 手动实现 Future：与 async 闭包/函数的对照
// ============================================================

/// 手写 Future 类型：展示 async 语法糖背后的事情
pub struct ReadyValue(pub i32);

impl Future for ReadyValue {
    type Output = i32;

    fn poll(self: Pin<&mut Self>, _cx: &mut std::task::Context<'_>) -> std::task::Poll<i32> {
        std::task::Poll::Ready(self.0)
    }
}

/// 使用手写 Future：async 块中直接 await 它
pub async fn manual_future_example() {
    let future = ReadyValue(99);
    let value = future.await;
    println!("手写 Future 返回: {value}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_let_chains() {
        let_chains_example();
    }

    #[test]
    fn test_let_else() {
        assert_eq!(let_else_example(), Some(84));
    }

    #[test]
    fn test_let_else_none_path() {
        // 覆盖 else 分支：配置为 None 时返回 None
        let result = (|| {
            let config: Option<String> = None;
            let Some(value_str) = config else {
                return None;
            };
            value_str.parse::<i32>().ok()
        })();
        assert_eq!(result, None);
    }

    #[test]
    fn test_async_closure() {
        futures::executor::block_on(async_closure_example());
    }

    #[test]
    fn test_manual_future() {
        futures::executor::block_on(manual_future_example());
    }

    #[test]
    fn test_trait_upcasting() {
        trait_upcasting_example();
    }

    #[test]
    fn test_const_generic_inference() {
        const_generic_inference_example();
        assert_eq!(all_false_check(), [false; 3]);
    }

    fn all_false_check() -> [bool; 3] {
        fn all_false<const LEN: usize>() -> [bool; LEN] {
            [false; _]
        }
        all_false::<3>()
    }

    #[test]
    fn test_format_capture() {
        format_capture_example();
    }
}
