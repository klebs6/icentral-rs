use icentral_3p::{serde_json, FloatOrd, Json, Queue, Stack};

#[test]
fn reexports_ordering_and_json() {
    let mut sorted = [FloatOrd(0.5), FloatOrd(-2.0), FloatOrd(0.25)];
    sorted.sort();
    assert_eq!(sorted.map(|value| value.0), [-2.0, 0.25, 0.5]);
    let json: Json = serde_json::json!({"scores": sorted.map(|value| value.0)});
    assert_eq!(json["scores"][0], -2.0);
}

#[test]
fn queue_and_stack_preserve_their_ordering_contracts() {
    let mut queue = Queue::new();
    queue.queue(3).unwrap();
    queue.queue(5).unwrap();
    assert_eq!(queue.dequeue().unwrap(), 3);
    assert_eq!(queue.dequeue().unwrap(), 5);
    assert!(queue.dequeue().is_none());

    let stack = Stack::new();
    stack.push(3);
    stack.push(5);
    assert_eq!(stack.pop(), Some(5));
    assert_eq!(stack.pop(), Some(3));
    assert_eq!(stack.pop(), None);
}
