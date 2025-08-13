/// # 宏（Macro）指的是 Rust 中一系列的功能。
/// 使用 `macro_rules!` 的声明（Declarative）宏，和三种过程（Procedural）宏：
/// - 自定义 `#[derive]` 宏在结构体和枚举上指定通过 `derive` 属性添加的代码
/// - 类属性（Attribute-like）宏定义可用于任意项的自定义属性
/// - 类函数宏看起来像函数不过作用于作为参数传递的 token
/// ## 用途说明
///
/// | 指示符       | 类型           | 用途                                                         |
/// | ------------- | -------------- | ------------------------------------------------------------ |
/// | `$ident`      | 标识符         | 匹配一个标识符（例如变量名或函数名）                         |
/// | `$expr`       | 表达式         | 匹配任意表达式                                               |
/// | `$stmt`       | 语句           | 匹配任意语句                                                 |
/// | `$ty`         | 类型           | 匹配任意类型                                                 |
/// | `$pat`        | 模式           | 匹配任意模式（例如函数参数）                                 |
/// | `$path`       | 路径           | 匹配模块路径或类型路径                                       |
/// | `$item`       | 项             | 匹配任意项（例如函数、结构体、枚举等）                       |
/// | `$vis`        | 可见性         | 匹配可见性修饰符（例如 `pub` 或 `crate`）                    |
/// | `$lifetime`   | 生命周期       | 匹配生命周期标识符                                           |
/// | `$tt`         | 令牌树         | 匹配任意令牌树，可以包含多个令牌                             |
/// | `$crate`      | 特殊路径       | 匹配当前 crate 的路径                                        |
/// | `$block`      | 块             | 匹配代码块 `{ ... }`                                         |
/// | `$meta`       | 元数据         | 匹配元数据（例如属性）                                       |
/// | `$literal`    | 字面量         | 匹配字面量（例如 `42` 或 `"hello"`）                         |
///
/// 宏在参数列表中可以使用 `+` 来表示一个参数可能出现一次或多次，使用 `*` 来表示该参数可能出现零次或多次.
/// `#[macro_export]` 标注说明，只要将定义了宏的 crate 引入作用域，宏就应当是可用的。如果没有该标注，这个宏就不能被引入作用域

//宏 指示符使用示例
/// 宏功能模块，每个宏独立实现并通过单元测试验证
mod macro_demos {
    // ==============================================
    // 1. 结构体定义宏
    // 知识点：
    // - 元数据 (#[$meta:meta]) 匹配属性
    // - 可见性 ($vis:vis) 处理
    // - 标识符 ($struct_name:ident) 匹配
    // - 重复模式 $(...),* 用于结构体字段
    // - 可选尾随逗号 $(,)? 使宏调用更灵活
    // ==============================================
    #[macro_export]
    macro_rules! define_struct {
        (
            $(#[$meta:meta])*
            $vis:vis struct $struct_name:ident {
                $(
                    $(#[$field_meta:meta])*
                    $field_vis:vis $field_name:ident: $field_ty:ty
                ),* $(,)?
            }
        ) => {
            $(#[$meta])*
            $vis struct $struct_name {
                $(
                    $(#[$field_meta])*
                    $field_vis $field_name: $field_ty,
                )*
            }

            impl $struct_name {
                $vis fn new($($field_name: $field_ty),*) -> Self {
                    Self { $($field_name),* }
                }

                #[allow(dead_code)]
                $vis fn print_info(&self) {
                    println!("Struct {} info:", stringify!($struct_name));
                    $(
                        println!("- {}: {:?}", stringify!($field_name), self.$field_name);
                    )*
                }
            }
        };
    }

    // ==============================================
    // 2. 函数定义宏
    // 知识点：
    // - 语句 ($stmt:stmt) 匹配
    // - 可选返回类型 $(-> $ret_ty:ty)?
    // - 参数标识符 ($param:ident) 和类型 ($param_ty:ty)
    // ==============================================
    #[macro_export]
    macro_rules! define_function {
        (
            $(#[$fn_meta:meta])*
            $vis:vis fn $fn_name:ident(
                $($param:ident: $param_ty:ty),*
            ) $(-> $ret_ty:ty)? {
                $($stmt:stmt)*
            }
        ) => {
            $(#[$fn_meta])*
            $vis fn $fn_name(
                $($param: $param_ty),*
            ) $(-> $ret_ty)? {
                println!("[LOG] Calling function: {}", stringify!($fn_name));
                $($stmt)*
            }
        };
    }

    // ==============================================
    // 3. 表达式调试宏
    // 知识点：
    // - 表达式 ($expr:expr) 匹配
    // - 使用块 {} 创建新作用域
    // ==============================================
    #[macro_export]
    macro_rules! debug_expr {
        ($expr:expr) => {{
            let result = $expr;
            println!("[DEBUG] {} = {:?}", stringify!($expr), result);
            result
        }};
    }

    // ==============================================
    // 4. 模式匹配宏
    // 知识点：
    // - 使用完整match语法
    // - 添加分号分隔表达式和匹配块
    // ==============================================
    #[macro_export]
    macro_rules! match_macro {
        ($($t:tt)*) => {
            match $($t)*
        };
    }

    // ==============================================
    // 5. Trait实现宏
    // 知识点：
    // - 生命周期 ($lt:lifetime) 处理
    // - trait和类型标识符匹配
    // - 项 ($items:item) 捕获实现内容
    // ==============================================
    #[macro_export]
    macro_rules! impl_trait {
        (
            impl<$lt:lifetime> $trait:ident for $ty:ty {
                $($items:item)*
            }
        ) => {
            impl<$lt> $trait for $ty {
                $($items)*
            }
        };
    }

    // ==============================================
    // 6. 块处理宏
    // 知识点：
    // - 块 ($block:block) 匹配
    // - 在宏中插入前后代码
    // ==============================================
    #[macro_export]
    macro_rules! with_block {
        ($block:block) => {{
            println!("Before block");
            $block;
            println!("After block");
        }};
    }

    // ==============================================
    // 7. 常量定义宏
    // 知识点：
    // - 字面量 ($literal:literal) 匹配
    // - 生成常量项
    // ==============================================
    #[macro_export]
    macro_rules! define_const {
        (pub const $name:ident: $ty:ty = $literal:literal;) => {
            pub const $name: $ty = $literal;
        };
    }
}

// ==============================================
// 单元测试模块
// ==============================================
#[cfg(test)]
mod tests {
    use super::*;
    use crate::debug_expr;
    use crate::define_const;
    use crate::define_function;
    use crate::define_struct;
    use crate::impl_trait;
    use crate::match_macro;
    use crate::with_block;

    // 1. 测试结构体定义宏
    #[test]
    fn test_define_struct() {
        define_struct! {
            #[derive(Debug)]
            pub struct Point {
                pub x: i32,
                pub y: i32,
            }
        }

        let p = Point::new(10, 20);
        p.print_info();
        assert_eq!(p.x, 10);
        assert_eq!(p.y, 20);
    }

    // 2. 测试函数定义宏
    #[test]
    fn test_define_function() {
        define_function! {
            pub fn multiply(a: i32, b: i32) -> i32 {
                a * b
            }
        }

        assert_eq!(multiply(3, 4), 12);
    }

    // 3. 测试表达式调试宏
    #[test]
    fn test_debug_expr() {
        let result = debug_expr!(2 + 3 * 4);
        assert_eq!(result, 14);
    }

    // 4. 测试模式匹配宏
    #[test]
    fn test_match_macro() {
        let value = Some(42);
        let result = match_macro! {
            value {
                Some(n) => n * 2,
                None => 0,
            }
        };
        assert_eq!(result, 84);
    }

    // 5. 测试Trait实现宏
    #[test]
    fn test_impl_trait() {
        trait Greet {
            fn greet(&self) -> String;
        }

        impl_trait! {
            impl<'a> Greet for &'a str {
                fn greet(&self) -> String {
                    format!("Hello, {}!", self)
                }
            }
        }

        assert_eq!("world".greet(), "Hello, world!");
    }

    // 6. 测试块处理宏
    #[test]
    fn test_with_block() {
        with_block!({
            let x = 10;
            assert_eq!(x, 10);
        });
    }

    // 7. 测试常量定义宏
    #[test]
    fn test_define_const() {
        define_const! {
            pub const MAX_SIZE: usize = 1024;
        }
        assert_eq!(MAX_SIZE, 1024);
    }
}
//region 标准库可派生trait使用示例以及作用说明

//Debug
//作用：为类型实现调试格式化功能，允许使用 {:?} 格式化符号打印类型的调试信息。
//使用场景：调试时打印结构体或枚举的内容。
// #[derive(Debug)]
// struct Point {
//     x: i32,
//     y: i32,
// }

// fn main() {
//     let p = Point { x: 10, y: 20 };
//     println!("{:?}", p); // 输出：Point { x: 10, y: 20 }
// }

//Clone
// 作用：为类型实现 clone 方法，允许创建值的深拷贝。
// 使用场景：需要复制一个值而不是移动它时。
//#[derive(Clone, Debug)]
// struct Point {
//     x: i32,
//     y: i32,
// }

// fn main() {
//     let p1 = Point { x: 10, y: 20 };
//     let p2 = p1.clone(); // 深拷贝 p1
//     println!("{:?}", p2); // 输出：Point { x: 10, y: 20 }
// }

//Copy
// 作用：为类型实现 Copy trait，表示该类型可以通过简单的位拷贝（浅拷贝）来复制，而不是通过 Clone 的深拷贝。
// 使用场景：适用于小型、简单的类型（如整数、浮点数、布尔值等）。
// 注意：Copy 依赖于 Clone，因此通常与 Clone 一起派生。
// #[derive(Copy, Clone, Debug)]
// struct Point {
//     x: i32,
//     y: i32,
// }

// fn main() {
//     let p1 = Point { x: 10, y: 20 };
//     let p2 = p1; // 浅拷贝 p1
//     println!("{:?}", p2); // 输出：Point { x: 10, y: 20 }
// }

//PartialEq 和 Eq
// 作用：
//     PartialEq：为类型实现部分相等比较（== 和 !=）。
//     Eq：表示类型满足完全相等关系（自反性、对称性、传递性）。
// 使用场景：需要比较两个值是否相等时。
// 注意：Eq 依赖于 PartialEq，因此通常与 PartialEq 一起派生。
//#[derive(PartialEq, Eq, Debug)]
// struct Point {
//     x: i32,
//     y: i32,
// }

// fn main() {
//     let p1 = Point { x: 10, y: 20 };
//     let p2 = Point { x: 10, y: 20 };
//     println!("{}", p1 == p2); // 输出：true
// }

//Hash
// 作用：为类型实现哈希功能，允许将值用作哈希表的键。
// 使用场景：需要将类型用作 HashMap 或 HashSet 的键时。
// use std::collections::HashMap;
// #[derive(Hash, Eq, PartialEq, Debug)]
// struct Point {
//     x: i32,
//     y: i32,
// }

// fn main() {
//     let mut map = HashMap::new();
//     let p = Point { x: 10, y: 20 };
//     map.insert(p, "Point A");
//     println!("{:?}", map.get(&Point { x: 10, y: 20 })); // 输出：Some("Point A")
// }

// Default
// 作用：为类型实现 default 方法，返回该类型的默认值。
// 使用场景：需要为类型提供默认值时。
//     #[derive(Default, Debug)]
// struct Point {
//     x: i32,
//     y: i32,
// }

// fn main() {
//     let p: Point = Default::default();
//     println!("{:?}", p); // 输出：Point { x: 0, y: 0 }
// }

//Serialize 和 Deserialize（需要 serde 库）
// 作用：
//     Serialize：将类型序列化为字符串或其他格式。
//     Deserialize：将字符串或其他格式反序列化为类型。
// 使用场景：需要将类型序列化或反序列化时（例如 JSON、YAML 等）。
// 注意：需要引入 serde 库并启用 derive 特性。
// use serde::{Serialize, Deserialize};

// #[derive(Serialize, Deserialize, Debug)]
// struct Point {
//     x: i32,
//     y: i32,
// }

// fn main() {
//     let p = Point { x: 10, y: 20 };
//     let serialized = serde_json::to_string(&p).unwrap();
//     println!("Serialized: {}", serialized); // 输出：{"x":10,"y":20}

//     let deserialized: Point = serde_json::from_str(&serialized).unwrap();
//     println!("Deserialized: {:?}", deserialized); // 输出：Point { x: 10, y: 20 }
// }
//endregion
