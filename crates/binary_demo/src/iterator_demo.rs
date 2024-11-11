/// 迭代器
/// 迭代器模式允许你对一个序列的项进行某些处理。迭代器（iterator）负责遍历序列中的每一项和决定序列何时结束的逻辑。当使用迭代器时，我们无需重新实现这些逻辑。
/// 在 Rust 中，迭代器是 惰性的（lazy），这意味着在调用方法使用迭代器之前它都不会有效果

#[test]
pub fn iterator_test() {
    let v = vec![1, 2, 3];
    //创建v 的迭代器
    let v1_iter = v.iter();
    for val in v1_iter {
        eprintln!("val = {:?}", val);
    }
}

///调用 next 方法的方法被称为 消费适配器（consuming adaptors），因为调用他们会消耗迭代器
/// 这个方法获取迭代器的所有权并反复调用 next 来遍历迭代器，因而会消费迭代器。
/// 当其遍历每一个项时，它将每一个项加总到一个总和并在迭代完成时返回总和

#[test]
fn iterator_sum() {
    let v1 = vec![1, 2, 3];

    let v1_iter = v1.iter();

    let total: i32 = v1_iter.sum();

    assert_eq!(total, 6);
}
//在 Iter<'_, T> 中，'_' 是一个生命周期省略符，表示迭代器的生命周期与传入的引用相同。
