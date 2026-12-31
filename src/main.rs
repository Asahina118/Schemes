mod huffman;
mod bin_tree;

fn main() {

     /*
      * 'k'ompress:
      *     least frequency -> merge into a subtree, treat it as a node -> repeat
      *
      *     naive:
      *         hashmap m -> (char: u8, freq: i32)
      *         for c in str:
      *             m.put(c) default 1
      *
      *         for (key, val) in m:
      *             make a struct Node with Node* left_, Node* right_, freq_: i32, char_: u8
      *
      *         get min val in m twice (m1, m2), construct a new artificial char c w/ freq f = m1 +
      *         m2
      *         make the tree structure
      *
      *         => use priority to pop twice, and then insert
      *         algorithm looks something like:
      *             have a priority queue with Node*, comparator is Node->freq
      *             Node left = q.pop();
      *             Node right = q.pop();
      *             q.insert(new Node(.left_ = left, .right_ = right, .freq_ = left->freq_ +
      *             right_->freq_), .char_ = {some made up rule with this?})
      *
      *         resulting Node in q w/ q.size() == 1 -> root Node, returning to the caller
      *
      */

}
