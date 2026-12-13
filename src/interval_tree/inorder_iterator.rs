//! Provides an `Iterator` that yields elements in order of interval starting points.
use crate::interval_tree::interval::IntervalType;
use crate::interval_tree::interval_tree_node::IntervalTreeNode;
use crate::interval_tree::IntervalTreeEntry;

#[derive(Debug)]
enum State<'a, T, D>
where
    T: IntervalType,
{
    Initial,
    EmitLeft(Box<InorderIterator<'a, T, D>>),
    EmitSelf,
    EmitRight(Box<InorderIterator<'a, T, D>>),
    Done,
}

#[derive(Debug)]
pub struct InorderIterator<'a, T, D>
where
    T: IntervalType,
{
    root: Option<&'a IntervalTreeNode<T, D>>,
    current_state: State<'a, T, D>,
}

impl<'a, T, D> InorderIterator<'a, T, D>
where
    T: IntervalType,
{
    pub(crate) fn new(root: &'a IntervalTreeNode<T, D>) -> Self {
        Self {
            root: Some(root),
            current_state: State::Initial,
        }
    }

    pub(crate) fn empty() -> Self {
        Self {
            root: None,
            current_state: State::Done,
        }
    }
}

impl<'a, T, D> Iterator for InorderIterator<'a, T, D>
where
    T: IntervalType,
{
    type Item = &'a IntervalTreeEntry<T, D>;

    fn next(&mut self) -> Option<Self::Item> {
        let root = self.root?;

        loop {
            match &mut self.current_state {
                // The initial state is entered always.
                State::Initial => {
                    if let Some(left) = &root.left {
                        let iter = left.iter_inorder();
                        self.current_state = State::EmitLeft(Box::new(iter))
                    } else {
                        self.current_state = State::EmitSelf;
                    }
                }
                // Only happens when there is a left child,
                // enumerate until it is exhausted.
                State::EmitLeft(iter) => {
                    if let Some(value) = iter.next() {
                        return Some(value);
                    }
                    self.current_state = State::EmitSelf;
                }
                // The "self" state is entered always.
                State::EmitSelf => {
                    if let Some(right) = &root.right {
                        let iter = right.iter_inorder();
                        self.current_state = State::EmitRight(Box::new(iter));
                    } else {
                        self.current_state = State::Done;
                    }
                    return Some(&root.entry);
                }
                // Only happens when there is a right child,
                // enumerate until it is exhausted.
                State::EmitRight(iter) => {
                    if let Some(value) = iter.next() {
                        return Some(value);
                    }
                    self.current_state = State::Done;
                }
                // The "Done" state is entered last.
                State::Done => {
                    return None;
                }
            }
        }
    }
}

#[cfg(test)]
mod test {
    use crate::interval_tree::interval_tree_node::{test::construct_test_root_node, ChildNode};
    use crate::interval_tree::{InorderIterator, IntervalTreeNode, IntervalType};

    #[test]
    fn adapters_only_cover_remaining_elements() {
        let root = construct_test_root_node();
        let mut iter = root.iter_inorder();
        iter.next();
        assert_eq!(iter.count(), 5);

        let mut iter = root.iter_inorder();
        iter.next();
        let mut visited = 0;
        iter.for_each(|_| visited += 1);
        assert_eq!(visited, 5);

        let mut iter = root.iter_inorder();
        assert_eq!(iter.by_ref().count(), 6);
        assert!(iter.last().is_none());
    }

    #[test]
    fn iteration_when_empty_works() {
        let mut iter = InorderIterator::<i32, ()>::empty();
        assert!(iter.next().is_none());
    }

    #[test]
    fn iteration_works() {
        let root = construct_test_root_node();

        // Collect the expected nodes.
        let mut expected = Vec::default();
        collect_inorder(&root, &mut expected);

        // Reverse the collection for easier handling.
        // This allows us to pop elements from the back until
        // the set is empty.
        expected.reverse();

        // Act / Assert
        for node in root.iter_inorder() {
            let expected_node = expected.pop();
            assert!(expected_node.is_some());
            assert_eq!(expected_node.unwrap().entry.interval, node.interval);
        }
    }

    #[test]
    fn for_each_works() {
        let root = construct_test_root_node();

        // Collect the expected nodes.
        let mut expected = Vec::default();
        collect_inorder(&root, &mut expected);

        // Act
        let mut collected = Vec::default();
        root.iter_inorder().for_each(|node| collected.push(node));

        // Assert
        assert_eq!(expected.len(), collected.len());
        for (expected_node, node) in expected.into_iter().zip(collected) {
            assert_eq!(expected_node.entry.interval, node.interval);
        }
    }

    fn collect_inorder<'a, T, D>(
        node: &'a IntervalTreeNode<T, D>,
        out: &mut Vec<&'a IntervalTreeNode<T, D>>,
    ) where
        T: IntervalType,
    {
        collect_inorder_child(&node.left, out);
        out.push(node);
        collect_inorder_child(&node.right, out);
    }

    fn collect_inorder_child<'a, T, D>(
        node: &'a ChildNode<T, D>,
        out: &mut Vec<&'a IntervalTreeNode<T, D>>,
    ) where
        T: IntervalType,
    {
        if node.is_none() {
            return;
        }

        collect_inorder(&node.as_ref().unwrap(), out);
    }
}
