// cargo 工作空间下的库项目编写集成测试示例
//注指定生成的库类型 crate-type = ["rlib"] 才能运行集成测试，这是rust的默认类型
#[test]
fn test_add() {
    assert_eq!(library_demo::add(3, 2), 5);
}
