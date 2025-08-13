#![allow(dead_code, unused_variables, unused_imports, unused_macros)]

// 基础概念模块
mod basic {
    pub mod array;
    pub mod r#enum;
    pub mod scalar;
    pub mod tuple;
}

// 数据结构模块
mod data_structures {
    pub mod hash_map;
    pub mod hash_set;
    pub mod string;
    pub mod r#struct;
    pub mod vec;
}

// 流程控制模块
mod flow_control {
    pub mod condition;
    pub mod r#loop;
    pub mod pattern_match;
}

// 错误处理模块
mod error_handling {
    pub mod option;
    pub mod panic;
    pub mod result;
}

fn main() {
    println!("Rust 基础概念演示程序");
}

#[cfg(test)]
mod tests {
    use super::*;
}
