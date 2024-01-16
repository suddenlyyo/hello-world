///# 在 Rust 中，在同步方法中调用异步方法并提高性能的做法是使用async-std 提供的 block_on 函数来等待异步方法的结果，而不必每次都创建一个新的异步运行时
///```
///在 Rust 中，同步方法中调用异步方法需要使用异步运行时来运行异步代码。一种常见的做法是，在同步方法中创建一个 tokio 的运行时（或其他异步运行时），并在其中运行异步代码。
/// use tokio::runtime::Runtime;
/// struct MyStruct {}
///
/// impl MyStruct {
///     fn sync_method(&self) -> String {
///         // 创建一个 tokio 运行时
///         let rt = Runtime::new().unwrap();
///
///         // 使用 tokio 运行时来运行异步代码
///         let result = rt.block_on(async {
///             async_method().await
///         });
///
///         format!("Result: {}", result)
///     }
/// }
///
/// async fn async_method() -> String {
///     // 异步方法的实现
///     "Async result".to_owned()
/// }
/// 在上面的例子中，sync_method() 是一个同步方法，它创建了一个 tokio 运行时，并使用 block_on() 方法来等待异步方法 async_method() 的完成。在异步方法完成后，sync_method() 将异步方法的结果转换为字符串，并返回一个格式化的字符串。
/// 需要注意的是，这种方式在某些情况下可能会导致性能问题，因为每次调用同步方法都会创建一个新的异步运行时。在高性能的应用程序中，可以考虑将异步运行时作为参数传递给同步方法，以避免重复创建。
///```
/// # rust同步方法中如何调用异步方法并提高性能
/// 在 Rust 中，在同步方法中调用异步方法并提高性能的做法是使用async-std 提供的 block_on 函数来等待异步方法的结果，而不必每次都创建一个新的异步运行时
/// ```
/// use async_std::task;
///
/// struct MyStruct {}
///
/// impl MyStruct {
///     fn sync_method(&self) -> String {
///         // 在同步方法中等待异步方法的结果
///         let result = task::block_on(async {
///             async_method().await
///         });
///
///         format!("Result: {}", result)
///     }
/// }
///
/// async fn async_method() -> String {
///     // 异步方法的实现
///     "Async result".to_owned()
/// }
///```
///在上面的例子中，sync_method() 是一个同步方法，它使用 async-std 提供的 block_on() 函数等待异步方法 async_method() 的完成。在异步方法完成后，sync_method() 将异步方法的结果转换为字符串，并返回一个格式化的字符串。
/// 需要注意的是，这种方式仍然会阻塞同步线程，因此在高性能的应用程序中，可以考虑将异步方法移动到异步上下文中以获得更好的性能。
///
/// 在 Rust 中，要在同步方法中调用异步方法并不损失性能，需要使用异步运行时来执行异步代码。一种常见的做法是，在启动应用程序时创建一个异步运行时，并将其作为参数传递给所有需要异步操作的方法
///```
/// use std::sync::{Arc, Mutex};
/// use std::thread;
/// use tokio::runtime::{Builder, Runtime};
///
/// struct MyStruct {
///     rt: Arc<Mutex<Runtime>>,
/// }
///
/// impl MyStruct {
///     fn new() -> MyStruct {
///         // 创建一个异步运行时
///         let rt = Arc::new(Mutex::new(Builder::new().build().unwrap()));
///
///         MyStruct { rt }
///     }
///
///     fn sync_method(&self) -> String {
///         // 使用异步运行时在异步上下文中运行异步代码
///         let result = self.rt.lock().unwrap().block_on(async {
///             async_method().await
///         });
///
///         format!("Result: {}", result)
///     }
/// }
///
/// async fn async_method() -> String {
///     // 异步方法的实现
///     "Async result".to_owned()
/// }
///```
///在上面的例子中，MyStruct 包含一个 tokio 运行时，它在启动应用程序时创建。在同步方法 sync_method() 中，我们使用 block_on() 方法在异步上下文中运行异步方法 async_method()。由于我们已经在启动应用程序时创建了异步运行时，因此可以避免每次都创建一个新的异步运行时，从而提高性能。
/// 需要注意的是，这种方式需要在多线程环境中使用，因为同步方法会阻塞当前线程。在单线程应用程序中，可以考虑将异步方法转换为同步调用以避免性能损失。
#[allow(dead_code)]
struct Demo {}
