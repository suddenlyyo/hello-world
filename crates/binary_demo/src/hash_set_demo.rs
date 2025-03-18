use std::collections::HashSet;

#[test]
fn hash_set_demo() {
    let mut set = HashSet::new();
    set.insert("apple");
    set.insert("banana");
    set.insert("orange");
    //插入重复元素
    set.insert("orange");
    //使用debug打印
    print!("{:?}", set);
    // 删除元素
    set.remove("banana");
    // 检查元素是否存在
    if set.contains("banana") {
        println!("Set contains 'banana'");
    } else {
        println!("Set does not contain 'banana'");
    }
    //遍历hashset
    for item in &set {
        println!("{}", item);
    }
}

#[test]
fn hash_set_demo2() {
    let set1: HashSet<_> = [1, 2, 3].iter().cloned().collect();
    let set2: HashSet<_> = [3, 4, 5].iter().cloned().collect();

    // 并集
    let union: HashSet<_> = set1.union(&set2).cloned().collect();
    println!("Union: {:?}", union);

    // 交集
    let intersection: HashSet<_> = set1.intersection(&set2).cloned().collect();
    println!("Intersection: {:?}", intersection);

    // 差集
    let difference: HashSet<_> = set1.difference(&set2).cloned().collect();
    println!("Difference: {:?}", difference);

    // 对称差集
    let symmetric_difference: HashSet<_> = set1.symmetric_difference(&set2).cloned().collect();
    println!("Symmetric Difference: {:?}", symmetric_difference);
}
