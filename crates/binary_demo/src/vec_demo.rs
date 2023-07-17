/**
 * vector demo
 */
#[allow(dead_code, unused_variables)]
#[test]
pub fn vec_test() {
    //可变的方式定义 vector
    let mut v = Vec::new();
    //更新
    v.push(3);
    //索引访问vector的元素
    let v2 = &v[0];
    //------宏定义vector-------
    let v1 = vec![1, 2, 3, 4, 5];
    //使用 get 方法以索引作为参数来返回一个 Option<&T>。
    let v3 = &v1[2];
    match v1.get(2) {
        Some(v3) => println!("获取到vec中的值{}", v3),
        None => println!("获取值失败"),
    }
    //遍历vector
    println!("遍历vector");
    for i in &v {
        println!("{}", i);
    }
}
