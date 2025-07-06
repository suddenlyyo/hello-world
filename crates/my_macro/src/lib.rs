// 在 Rust 2015 中：所有外部 crate 必须显式声明 extern crate。
// 在 Rust 2018+ 中：普通依赖可通过 Cargo.toml 自动引入，
// 但 proc_macro 在宏实现代码中仍需显式声明（因为它是特殊系统库）。
extern crate proc_macro;

use crate::proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput, ItemFn};

///派生宏（Derive Macros）
/// 使用场景：自动为类型实现 trait
/// 通过 #[derive(YourMacro)] 自动生成代码，减少重复样板代码。
/// 典型用例：
///    实现常用 trait：如 Debug、Clone、Serialize（serde 库）等。
///    自定义派生逻辑：为结构体/枚举生成领域特定代码（如 ORM 映射、协议编解码）。
///    标记 trait：通过派生宏添加元信息（如 #[derive(Component)] 在 ECS 框架中注册组件）。
#[proc_macro_derive(HelloMacroDerive)]
pub fn hello_macro_derive(input: TokenStream) -> TokenStream {
    // 将 Rust 代码解析为语法树以便进行操作
    let ast = parse_macro_input!(input as DeriveInput);
    // 获取结构体或枚举的名字
    let name = &ast.ident;

    // 构建 trait 实现
    let expanded = quote! {
        impl HelloMacro for #name {
            fn hello_macro() {
                println!("Hello, Macro! My name is {}", stringify!(#name));
            }
        }
    };

    // 返回生成的代码
    TokenStream::from(expanded)
}

///属性宏（Attribute Macros）
/// 使用场景：修改或扩展被标记的项
/// 通过 #[your_attr(...)] 附加到函数、结构体等上，修改其行为或生成新代码。
/// 典型用例：
///     Web 框架路由：如 Rocket 的 #[get("/")] 将函数转换为请求处理器。
///     测试框架：如 #[test] 或 #[tokio::test] 标记测试函数。
///     代码转换：生成 AOP 风格代码（如日志、性能监控）。
///     FFI 绑定：如 #[wasm_bindgen] 生成 WebAssembly 接口。
///     领域特定语言（DSL）：自定义语法（如状态机、配置解析）。
#[proc_macro_attribute]
pub fn my_test(_attr: TokenStream, item: TokenStream) -> TokenStream {
    // 解析输入的函数
    let input_fn = parse_macro_input!(item as ItemFn);
    // 获取函数的名称
    let fn_name = &input_fn.sig.ident;
    // 生成新的代码
    let expanded = quote! {
        fn #fn_name() {
            println!("Before calling the function");
            // 调用原始函数的逻辑
            #input_fn
            println!("After calling the function");
        }
    };

    // 将生成的代码转换回 TokenStream
    TokenStream::from(expanded)
}

///函数式宏（Function-like Macros）
///使用场景：类函数调用的代码生成
/// 通过 your_macro!(...) 调用，接受标记流（TokenStream）作为输入，生成任意代码。
/// 典型用例：
///     复杂代码模板：生成重复模式（如 vec![...] 初始化向量）。
///     嵌入式 SQL：如 sql!("SELECT * FROM table") 在编译时验证 SQL。
///     模式匹配增强：自定义 match 逻辑（如更强大的错误处理）。
///     编译时计算：基于输入生成常量表达式（如 CRC 表生成）。
#[proc_macro]
pub fn say_hello(_input: TokenStream) -> TokenStream {
    // 生成代码
    let expanded = quote! {
        println!("Hello, world!");
    };

    // 将生成的代码转换为 TokenStream
    TokenStream::from(expanded)
}
