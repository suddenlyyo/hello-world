use std::sync::mpsc;
use std::thread;
use std::time::Duration;

#[test]
fn multi_threading_demo() {
    let handle = thread::spawn(|| {
        for i in 1..10 {
            println!("hi number {} from the spawned thread!", i);
            thread::sleep(Duration::from_millis(1));
        }
    });

    for i in 1..5 {
        println!("hi number {} from the main thread!", i);
        thread::sleep(Duration::from_millis(1));
    }
    //调用 join 方法时，它会等待其线程结束
    //通过调用 handle 的 join 会阻塞当前线程直到 handle 所代表的线程结束。
    // 阻塞（Blocking） 线程意味着阻止该线程执行工作或退出
    handle.join().unwrap();
}
///# 使用消息传递在线程间传送数据
///Rust 中一个实现消息传递并发的主要工具是 通道（channel），Rust 标准库提供了其实现的编程概念.
//e.g.在一个线程生成值向通道发送，而在另一个线程会接收值并打印出来
#[test]
fn channel_demo() {
    let (tx, rx) = mpsc::channel();
    //使用 thread::spawn 来创建一个新线程并使用 move 将 tx 移动到闭包中这样新建线程就拥有 tx 了。
    // 新建线程需要拥有通道的发送端以便能向通道发送消息
    thread::spawn(move || {
        let val = String::from("hi");
        tx.send(val).unwrap();
    });
    let received = rx.recv().unwrap();
    println!("Got: {}", received);
}
