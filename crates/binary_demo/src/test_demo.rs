
//以下是测试相关属性
//test — 将函数标记为测试函数。
//ignore — 禁止测试此函数。
//注意:rustc 的测试套件支持使用 --include-ignored 参数选项来强制运行那些被忽略测试的函数。
//should_panic — 表示测试应该产生 panic。
#[test]
fn it_works() {
    assert_eq!(2 + 2, 4);
}

#[test]
#[ignore]
fn expensive_test() {
    // 需要运行一个小时的代码
}
#[test]
#[should_panic(expected = "值未匹配上")]
fn my_test() {
    assert_eq!(1, 2, "值未匹配上");
}