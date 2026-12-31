pub trait TreeNode<V> {

    fn get_left_child(&self)
        -> Option<&Self>;
    fn get_right_child(&self) 
        -> Option<&Self>;
    fn get_value<'a>(&self) -> &V;
}

pub fn serialize_binary_tree<T>(root: dyn TreeNode<Value = T>) 
-> Vec<u8> {
    // TODO: what is a good abstraction for this one?
    //
    //
    // what i need : 
    // root.get_left_child() -> Option<T>
    // root.get_right_child() -> Option<T>
    // root.get_value() -> T
    unimplemented!();
}
