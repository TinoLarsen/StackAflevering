pub struct Stack<T> {
    stack: Vec<T>,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Stack{
            stack: Vec::new()}
    }
   pub fn length(&self) -> usize {
        self.stack.len()
    }
    pub fn push(&mut self, item: T) {
        self.stack.push(item);
    }
    pub fn pop(&mut self) -> Option<T> {
        self.stack.pop()
    }
    pub fn peek(&self) -> Option<&T> {
        self.stack.last()
    }
    pub fn is_empty(&self) -> bool {
        self.stack.is_empty()
    }
    pub fn capacity(&self) -> usize {
        self.stack.capacity()
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pop_on_empty_returns_none() {
        let mut stack: Stack<i32> = Stack::new();
        assert_eq!(stack.pop(), None);
    }

    #[test]
    fn peek_on_empty_returns_none() {
        let stack: Stack<i32> = Stack::new();
        assert_eq!(stack.peek(), None);
    }

    #[test]
    fn lifo() {
        let mut stack = Stack::new();
        stack.push(1);
        stack.push(2);
        stack.push(3);

        assert_eq!(stack.pop(), Some(3));
        assert_eq!(stack.pop(), Some(2));
        assert_eq!(stack.pop(), Some(1));
    }

    #[test]
    fn peek_does_not_remove_element() {
        let mut stack = Stack::new();
        stack.push(10);

        let len_before = stack.length();
        stack.peek();
        let len_after = stack.length();

        assert_eq!(len_before, len_after);
    }

    #[test]
    fn is_empty_false_after_push() {
        let mut stack = Stack::new();
        stack.push(1);
        assert!(!stack.is_empty());
    }
}
