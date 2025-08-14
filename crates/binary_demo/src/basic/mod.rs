//! 基础概念模块
//! 
//! 包含Rust中的基础概念和类型，如：
//! - 变量绑定
//! - 标量类型
//! - 数组、元组、枚举
//! - 字符串和切片
//!
//! ## 知识点总结
//!
//! | 模块 | 主要内容 | 关键概念 |
//! |------|---------|---------|
//! | scalar | 标量类型 | i32, f64, bool, char |
//! | array | 数组 | 固定大小，相同类型 |
//! | tuple | 元组 | 不同类型组合 |
//! | enum | 枚举 | 类型安全的变体 |
//! | traits | 特性 | 抽象行为，关联类型 |
//! | conversion | 类型转换 | as, From/Into, Newtype模式 |
//! | phantom_types | 虚类型 | PhantomData, 零大小类型 |
//!
//! ## 使用示例
//!
//! ```rust
//! // 变量绑定
//! let x = 5;
//! let mut y = 10;
//! y += x;
//! println!("x = {}, y = {}", x, y);
//!
//! // 标量类型
//! let integer: i32 = 42;
//! let float: f64 = 3.14;
//! let boolean: bool = true;
//! let character: char = 'R';
//!
//! // 数组
//! let array = [1, 2, 3, 4, 5];
//! println!("数组的第一个元素: {}", array[0]);
//!
//! // 元组
//! let tuple = (500, 6.4, "Hello");
//! let (x, y, z) = tuple;
//! println!("元组元素: {}, {}, {}", x, y, z);
//!
//! // 枚举
//! enum Message {
//!     Quit,
//!     Move { x: i32, y: i32 },
//!     Write(String),
//!     ChangeColor(i32, i32, i32),
//! }
//!
//! let msg = Message::Write(String::from("hello"));
//! ```

pub mod scalar;
pub mod array;
pub mod tuple;
pub mod r#enum;
pub mod iterators;
pub mod variable_bindings;
pub mod modules;
pub mod testing;
pub mod unsafe_operations;
pub mod generics;
pub mod traits;
pub mod conversion;
pub mod phantom_types;
pub mod attributes;
pub mod raw_identifiers;
pub mod scoping_rules;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scalar() {
        scalar::integer_types();
        scalar::float_types();
        scalar::numeric_operations();
        scalar::boolean_type();
        scalar::char_type();
    }

    #[test]
    fn test_array() {
        array::array_basics();
        array::array_operations();
    }

    #[test]
    fn test_tuple() {
        tuple::tuple_basics();
        tuple::tuple_destructuring();
    }

    #[test]
    fn test_enum() {
        r#enum::enum_basics();
        r#enum::option_enum();
        r#enum::match_control();
    }

    #[test]
    fn test_iterators() {
        iterators::iterator_basics();
        iterators::iterator_adapters();
        iterators::consuming_adapters();
        iterators::custom_iterator();
    }

    #[test]
    fn test_variable_bindings() {
        variable_bindings::basic_bindings();
        variable_bindings::bindings_with_patterns();
        variable_bindings::type_annotations();
        variable_bindings::mutability();
        variable_bindings::scope_and_shadowing();
        variable_bindings::advanced_bindings();
    }

    #[test]
    fn test_modules() {
        modules::module_basics();
        modules::visibility_control();
        modules::using_use_keyword();
        modules::pub_use_reexports();
        modules::module_file_structure();
        modules::visibility_comparison();
        modules::module_best_practices();
    }

    #[test]
    fn test_testing() {
        testing::demonstrate_testing();
    }

    #[test]
    fn test_unsafe_operations() {
        unsafe_operations::demonstrate_unsafe_operations();
    }

    #[test]
    fn test_generics() {
        generics::demonstrate_generics();
    }

    #[test]
    fn test_traits() {
        traits::demonstrate_traits();
    }

    #[test]
    fn test_conversion() {
        conversion::as_keyword();
        conversion::from_into_traits();
        conversion::try_from_into_traits();
        conversion::parsing_strings();
        conversion::pointer_conversion();
    }

    #[test]
    fn test_phantom_types() {
        phantom_types::demonstrate_phantom_types();
    }

    #[test]
    fn test_attributes() {
        attributes::demonstrate_attributes();
    }

    #[test]
    fn test_raw_identifiers() {
        raw_identifiers::demonstrate_raw_identifiers();
    }

    #[test]
    fn test_scoping_rules() {
        scoping_rules::demonstrate_scoping_rules();
    }
}