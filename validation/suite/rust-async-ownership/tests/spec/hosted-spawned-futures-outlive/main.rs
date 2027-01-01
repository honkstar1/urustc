//! `F: 'static` of `fn spawn<F: Future + 'static>(task: F) -> Handle<F::Output>`
//! is asked of what an async block at the call holds, with its lifetimes.

use std::cell::Cell;
use std::future::{Future, ready};
use std::pin::{Pin, pin};
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

/// Where a task leaves its result.
struct Handle<T>(Rc<Cell<Option<T>>>);

#[derive(Default)]
struct Tasks(Vec<Pin<Box<dyn Future<Output = ()>>>>);

impl Tasks {
    fn spawn<F: Future + 'static>(&mut self, task: F) -> Handle<F::Output> {
        let result = Rc::new(Cell::new(None));
        let place = result.clone();
        let task = async move { place.set(Some(task.await)) };
        self.0.push(Box::pin(task));
        Handle(result)
    }

    fn run(&mut self) {
        let mut cx = Context::from_waker(Waker::noop());
        (self.0).retain_mut(|task| task.as_mut().poll(&mut cx).is_pending());
    }
}

trait Service<Q> {
    type Reply: Future<Output = u32>;
    fn call(&self, question: Q) -> Self::Reply;
}

struct Length;

impl<'q> Service<&'q str> for Length {
    type Reply = std::future::Ready<u32>;
    fn call(&self, question: &'q str) -> Self::Reply {
        ready(question.len() as u32)
    }
}

/// The clause lets a task hold the reply, whatever the question borrows.
fn later<'q, S: Service<&'q str>>(tasks: &mut Tasks, service: &S, question: &'q str) -> Handle<u32>
where
    S::Reply: 'static,
{
    #[cfg(question)]
    tasks.spawn(async move { question.len() });
    let reply = service.call(question);
    tasks.spawn(async move { reply.await + 1 })
}

fn main() {
    let mut tasks = Tasks::default();
    let handles = {
        let text = String::from("question");
        #[cfg(borrowed)]
        tasks.spawn(async { text.len() });
        let first = later(&mut tasks, &Length, &text);
        (first, tasks.spawn(async move { text + "!" }))
    };
    println!("{}", tasks.0.len());
    tasks.run();
    println!("{} {:?}", tasks.0.len(), handles.0.0.take());
    println!("{:?}", handles.1.0.take());

    // One that is polled where it stands may borrow.
    let text = String::from("here");
    let mut block = pin!(async { text.len() });
    let polled = block.as_mut().poll(&mut Context::from_waker(Waker::noop()));
    println!("{}", matches!(polled, Poll::Ready(4)));
}
