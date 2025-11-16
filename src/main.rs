use std::collections::{HashMap, VecDeque};

/// Represents a single match.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Match {
    /// The index of the pattern in the original pattern list.
    pub pattern_index: usize,
    /// The start byte index of the match in the text.
    pub start: usize,
    /// The end byte index (exclusive) of the match in the text.
    pub end: usize,
}

/// A node in the Aho-Corasick automaton's trie.
#[derive(Debug, Default)]
struct Node {
    /// Transitions to other nodes based on the input character.
    children: HashMap<char, usize>,
    /// The "failure link" - the ID of the node to go to on a mismatch.
    fail: usize,
    /// A list of pattern indices that end at this node.
    output: Vec<usize>,
}

/// The Aho-Corasick automaton.
#[derive(Debug)]
pub struct AhoCorasick {
    /// All nodes in the automaton, indexed by their ID (usize).
    /// Node 0 is always the root.
    nodes: Vec<Node>,
    /// The byte lengths of the patterns, indexed by pattern_index.
    pattern_lengths: Vec<usize>,
}

impl AhoCorasick {
    /// Creates a new Aho-Corasick automaton from a list of patterns.
    pub fn new(patterns: &[&str]) -> Self {
        let mut ac = AhoCorasick {
            // Start with a root node (index 0)
            nodes: vec![Node::default()],
            pattern_lengths: Vec::with_capacity(patterns.len()),
        };

        ac.build_trie(patterns);
        ac.build_failure_links();
        ac
    }

    /// 1. Builds the initial trie from the patterns.
    fn build_trie(&mut self, patterns: &[&str]) {
        for (pattern_index, &pattern) in patterns.iter().enumerate() {
            let mut current_node_id = 0; // Start at the root
            for c in pattern.chars() {
                // If a child exists for `c`, use it; otherwise create a new node
                let next_node_id = if let Some(&id) = self.nodes[current_node_id].children.get(&c) {
                    id
                } else {
                    let new_id = self.nodes.len();
                    self.nodes.push(Node::default());
                    self.nodes[current_node_id].children.insert(c, new_id);
                    new_id
                };
                current_node_id = next_node_id;
            }
            // This node is the end of a pattern.
            self.nodes[current_node_id].output.push(pattern_index);
            self.pattern_lengths.push(pattern.len());
        }
    }

    /// 2. Builds the failure links using a Breadth-First Search (BFS).
    fn build_failure_links(&mut self) {
        let mut queue: VecDeque<usize> = VecDeque::new();
        let root_id = 0;

        // The root's children (depth 1) all have the root as their failure link.
        let root_children: Vec<usize> = self.nodes[root_id].children.values().cloned().collect();
        for child_id in root_children {
            self.nodes[child_id].fail = root_id;
            queue.push_back(child_id);
        }

        // BFS to build links for all other nodes
        while let Some(parent_id) = queue.pop_front() {
            let children: Vec<(char, usize)> = self.nodes[parent_id]
                .children
                .iter()
                .map(|(&c, &id)| (c, id))
                .collect();
            
            for (char, child_id) in children {
                let mut fail_state_id = self.nodes[parent_id].fail;

                // Follow failure links up until we find a state
                // that has a transition for `char`, or we hit the root.
                while self.nodes[fail_state_id].children.get(&char).is_none()
                    && fail_state_id != root_id
                {
                    fail_state_id = self.nodes[fail_state_id].fail;
                }

                // The failure link is the transition from the found state,
                // or the root if no transition exists.
                let fail_link = *self.nodes[fail_state_id]
                    .children
                    .get(&char)
                    .unwrap_or(&root_id);
                            
                let fail_outputs = self.nodes[fail_link].output.clone();
        
                self.nodes[child_id].fail = fail_link;
        
                // Propagate outputs from the failure link.
                // This ensures we find matches that are suffixes of other
                // matches (e.g., finding "he" when we match "she").
                self.nodes[child_id].output.extend(fail_outputs);
                        
                queue.push_back(child_id);
            }
        }
    }

    /// 3. Finds all matches of the patterns in the given text.
    pub fn find_matches(&self, text: &str) -> Vec<Match> {
        let mut results = Vec::new();
        let mut current_state_id = 0; // Start at the root

        for (i, c) in text.char_indices() {
            // Follow transitions or failure links
            while self.nodes[current_state_id].children.get(&c).is_none()
                && current_state_id != 0
            {
                current_state_id = self.nodes[current_state_id].fail;
            }

            // We either found a transition or are at the root
            current_state_id = *self.nodes[current_state_id]
                .children
                .get(&c)
                .unwrap_or(&0);

            // If this new state has outputs, we found a match!
            if !self.nodes[current_state_id].output.is_empty() {
                // `i` is the byte index of the *start* of char `c`.
                // `c.len_utf8()` is its byte length.
                let end_index = i + c.len_utf8();

                for &pattern_index in &self.nodes[current_state_id].output {
                    let len = self.pattern_lengths[pattern_index];
                    let start_index = end_index - len;
                    results.push(Match {
                        pattern_index,
                        start: start_index,
                        end: end_index,
                    });
                }
            }
        }
        results
    }
}

// --- Main function to run the implementation ---
fn main() {
    let patterns = &["he", "she", "his", "hers"];
    let text = "ahishers";

    let ac = AhoCorasick::new(patterns);
    let matches = ac.find_matches(text);

    println!("Building automaton for: {:?}", patterns);
    println!("Finding matches in: '{}'", text);
    println!("Found {} matches:", matches.len());
    
    for mat in matches {
        println!(
            "- Pattern '{}' (index {}) found at [{}..{}]",
            patterns[mat.pattern_index],
            mat.pattern_index,
            mat.start,
            mat.end
        );
    }
}