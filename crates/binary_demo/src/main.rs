#![allow(dead_code, unused_variables, unused_imports, unused_macros)]

// 模块声明：各子模块的详细结构与文档见对应目录下的 mod.rs
// basic               基础概念（标量、枚举、泛型、trait、现代语法等）
// data_structures     数据结构（Vec、String、HashMap、智能指针等）
// flow_control        流程控制（条件、循环、模式匹配）
// error_handling      错误处理（Option、Result、panic、标准错误）
// compatibility       兼容性（版本兼容、元编程）
// concurrency         并发（线程、消息传递、共享状态、Send/Sync）
// advanced            高级概念（闭包、声明宏、生命周期）
mod advanced;
mod basic;
mod compatibility;
mod concurrency;
mod data_structures;
mod error_handling;
mod flow_control;

fn main() {
    println!("Rust 基础概念演示程序");
    println!("使用 cargo test 运行所有测试示例");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_modules() {
        // 测试所有模块是否能正常编译和运行
        // 具体测试在各模块内部完成
    }
}
