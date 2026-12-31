use std::collections::{BinaryHeap, HashMap};
use std::cmp::{Reverse, Ordering};

struct MinHeap<T: Ord> {
    bin_heap: BinaryHeap<Reverse<T>>
}

impl<T: Ord> MinHeap<T> {
    fn new() -> Self {
        Self { bin_heap: BinaryHeap::new() }
    }

    fn push(&mut self, val: T) {
        self.bin_heap.push(Reverse(val));
    }

    fn pop(&mut self) -> Option<T> {
        self.bin_heap.pop().map(|Reverse(x)| x)
    }

    fn len(&self) -> usize {
        self.bin_heap.len()
    }
}

#[derive(Eq, PartialEq)]
struct HuffmanTreeNode<T> {
    value: T,
    freq: i32,
    left_child: Option<Box<HuffmanTreeNode<T>>>,
    right_child: Option<Box<HuffmanTreeNode<T>>>
}

impl<T> HuffmanTreeNode<T> {
    fn new(value: T, freq: i32) -> Self {
        Self {
            value,
            freq,
            left_child: None,
            right_child: None
        }
    }

    // pushing to min_heap is a copy, and the TreeNode is owned by parent
    fn from_child(value: T, freq: i32, left_child: HuffmanTreeNode<T>, right_child: HuffmanTreeNode<T>) -> Self {
        Self {
            value,
            freq,
            left_child: Some(Box::new(left_child)),
            right_child: Some(Box::new(right_child))
        }
    }
}

use super::bin_tree;

impl<T> bin_tree::TreeNode for HuffmanTreeNode<T> {
    type Value = T;

    fn get_left_child<'a>(&'a self) -> Option<&'a HuffmanTreeNode<T>> {
        self.left_child.as_ref()
    }

    fn get_right_child<'a>(&'a self) -> Option<&'a HuffmanTreeNode<T>> {
        self.right_child.as_ref()
    }

    fn get_value<'a>(&'a self) -> &'a Self::Value {
        &self.value
    }
}

impl<T: Ord> Ord for HuffmanTreeNode<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.freq.cmp(&other.freq)
    }
}

impl<T: Ord> PartialOrd for HuffmanTreeNode<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(&other))
    }
}

#[derive(Debug, Default)]
pub enum EncodeError {
    #[default]
    DefaultError,
    MinHeapError(String)
}

#[derive(Debug, Default)]
pub enum SerializationError {
    #[default]
    DefaultError
}

// output a encoding scheme hashmap original_byte |-> encoded_byte
fn build_lookup_table(node: HuffmanTreeNode<u8>) -> HashMap<u8, Vec<u8>> {
    fn recur(
        node: &HuffmanTreeNode<u8>,
        encoding_map: &mut HashMap<u8, Vec<u8>>,
        encoded_byte: &mut Vec<u8>

    ) {
        if node.left_child == None { // huffman coding tree are full
            let val = node.value;
            let freq = node.freq;
            dbg!("reached leaf node: (val={:?}, freq={:?})", val, freq);
            encoding_map.insert(node.value, encoded_byte.clone());
            return;
        }
        encoded_byte.push(0);
        recur(node.left_child.as_deref().unwrap(), encoding_map, encoded_byte);
        encoded_byte.pop();

        encoded_byte.push(1);
        recur(node.right_child.as_deref().unwrap(), encoding_map, encoded_byte);
        encoded_byte.pop();
    }

    let mut encoding_map = HashMap::<u8, Vec<u8>>::new();
    let mut backtrack_queue: Vec<u8> = vec![];
    recur(&node, &mut encoding_map, &mut backtrack_queue);
    encoding_map
}

pub fn encode(byte_stream: &[u8]) -> Result<(Vec<u8>, HashMap<u8, Vec<u8>>), EncodeError> {
    let mut min_heap = MinHeap::<HuffmanTreeNode<u8>>::new();
    let mut hash_map: HashMap<u8, i32> = HashMap::new();
    for byte in byte_stream {
        if !hash_map.contains_key(byte) {
            hash_map.insert(*byte, 1);
        } else {
            let freq = hash_map.get(byte).unwrap();
            hash_map.insert(*byte, freq + 1);
        }
    }
    for (byte, freq) in hash_map {
        let node = HuffmanTreeNode::<u8>::new(byte, freq);
        min_heap.push(node);
    }
    for _ in 0..min_heap.len()-1 {
        let node_1 = min_heap.pop().unwrap();
        let node_2 = min_heap.pop().unwrap();
        dbg!("trying to merge two nodes below: ", node_1.value, node_2.value, node_1.freq, node_2.freq);
        let node_merged = HuffmanTreeNode::from_child(
            b'`', 
            node_1.freq + node_2.freq,
                node_1,
                node_2
            );
        min_heap.push(node_merged);
    }
    let root = min_heap.pop().unwrap();
    let lookup_table = build_lookup_table(root);
    let mut encoded_result = Vec::<u8>::new();
    for byte in byte_stream {
        let encoded_byte_vec = lookup_table.get(&byte).unwrap();
        for encoded_byte in encoded_byte_vec {
            encoded_result.push(*encoded_byte);
        }
    }
    Ok((encoded_result, lookup_table))
} // reminder that u8, i32, etc.. implements the Copy trait, so the glob
  // operator is a copy, for objects without the Copy trait, passing *obj here is prohibited. You
  // have to pass with .clone() function

pub fn serialize(
    huffman_encoded_result: &[u8], 
    huffman_encoding_scheme: HashMap<u8, Vec<u8>>
    ) -> Result<Vec<u8>, EncodeError> 
{
    // TODO: implement the metadata format. Aside from the trivial len concatenation, any other
    // better ways?
    unimplemented!();
}

pub fn decode(byte_stream: &[u8]) -> Vec<char> {
    // TODO: implement, need encoding scheme :(
    // the part where you get the hash map should be in the decoding part instead for the encoding
    // part. The hashmap in the encoding part is for debuggin usage
    unimplemented!();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unwrap_result(result: Result<(Vec<u8>, HashMap<u8, Vec<u8>>), EncodeError>) {
        match result {
            Ok((result_stream, encoding_scheme)) => {
                dbg!("encoded the byte_stream. result:", result_stream, encoding_scheme);
            }
            Err(err) => {
                dbg!("failed to encode the byte stream", err);
            }
        }
    }

    #[test]
    fn test_encode() {
        let byte_stream = vec![b'A', b'a', b'a', b'c', b'd', b'c'];
        dbg!("input is ", &byte_stream);
        unwrap_result(encode(&byte_stream));

        let byte_stream = b"AbbaaaccccccArrest";
        dbg!("input is ", &byte_stream);
        unwrap_result(encode(byte_stream));
    }
}
