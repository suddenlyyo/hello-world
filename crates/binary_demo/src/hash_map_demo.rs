use std::collections::HashMap;

#[allow(dead_code, unused_variables, unused_imports)]
#[test]
pub fn hash_map() {
    let mut map = HashMap::new();
    //新建/覆盖map
    map.insert(1, 2);
    //只在键没有对应值时插入
    map.entry(1).or_insert(50);
    println!("{:?}", map);
    for (key, value) in &map {
        println!("key->{}:value->{}", key, value);
    }

    //使用一个元组的vector的collect 方法构建map
    let teams = vec![String::from("Blue"), String::from("Yellow")];
    let initial_scores = vec![10, 50];
    //使用zip方法来创建一个元组的vector，zip方法返回一个新的迭代器，该迭代器将迭代其他两个迭代器，返回一个元组
    let scores: HashMap<_, _> = teams.iter().zip(initial_scores.iter()).collect();
    println!("{:?}", scores);
    for (key, value) in &scores {
        println!("key->{}:value->{}", key, value);
    }
}
