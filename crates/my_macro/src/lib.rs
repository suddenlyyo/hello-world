//自定义derive宏;derive 只能用于结构体和枚举
extern crate proc_macro;

use crate::proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput, ItemFn};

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
// 自定义类属性宏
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
//自定义类函数宏
#[proc_macro]
pub fn say_hello(_input: TokenStream) -> TokenStream {
    // 生成代码
    let expanded = quote! {
        println!("Hello, world!");
    };

    // 将生成的代码转换为 TokenStream
    TokenStream::from(expanded)
}
