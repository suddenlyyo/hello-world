use futures::stream::{Stream, StreamExt}; // 引入 StreamExt trait 以使用 next() 方法
use std::pin::Pin;
use std::task::{Context, Poll};

// stream 相当于一个异步迭代器，
//允许我们逐个处理数据项，而不是一次性获取所有数据。
struct MyStream {
    count: u32,
}

impl MyStream {
    fn new() -> Self {
        MyStream { count: 0 }
    }
}

impl Stream for MyStream {
    type Item = u32;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        if this.count < 5 {
            this.count += 1;
            Poll::Ready(Some(this.count))
        } else {
            Poll::Ready(None)
        }
    }
}

//测试stream
#[tokio::test]
async fn stream_test() {
    let mut my_stream = MyStream::new();
    while let Some(value) = my_stream.next().await {
        println!("Received: {}", value);
    }
    println!("Stream completed");
}

//测试StreamExt
#[tokio::test]
async fn stream_ext_test() {
    let mut my_stream = MyStream::new();
    while let Some(value) = my_stream.next().await {
        println!("Received: {}", value);
    }
    println!("Stream completed");
}
