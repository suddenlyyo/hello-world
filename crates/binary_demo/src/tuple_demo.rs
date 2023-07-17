/// 元组是将*多种类型的多个值组合到一个复合类型*中的一种基本方式。元组的长度是固定的：声明后，它们就无法增长或缩小.
///没有任何值的元组 () 是一种特殊的类型，只有一个值，也写成 ()。该类型被称为单元类型（unit type），该值被称为单元值（unit value）。如果表达式不返回任何其他值，就隐式地返回单元值.

/**
 * 元组测试demo
 */
#[allow(dead_code, unused_variables)]
#[test]
pub fn tup_demo() {
    let tup = (500, 6.4, 1);
    // 想从元组中获取个别值，我们可以使用模式匹配来解构（destructure）元组的一个值
    let (x, y, z) = tup;

    println!("The value of y is: {}", y);
    //除了通过模式匹配进行解构外，我们还可以使用一个句点（.）连上要访问的值的索引来直接访问元组元素
    let x = (500, 6.4, 1);

    let five_hundred = x.0;

    let six_point_four = x.1;

    let one = x.2;
}
