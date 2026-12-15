use std::{
    collections::{HashMap, HashSet},
    fs, io,
};

type Graph = HashMap<u32, HashSet<u32>>;

fn main() -> io::Result<()> {
    part_one("inputs/day06.txt")?;
    Ok(())
}

fn part_one(filename: &str) -> io::Result<()> {
    let graph = create_graph(filename)?;
    let corners = find_corners(&graph);

    let center = find_center(&graph, corners[0]);

    println!("Center value: {}", center);

    Ok(())
}

fn create_graph(filename: &str) -> io::Result<HashMap<u32, HashSet<u32>>> {
    let content = fs::read_to_string(filename)?;
    let mut graph: Graph = HashMap::new();

    // parse out nodes and their neighbors from each line
    for line in content.lines() {
        if let Some((node, values)) = line.split_once('-') {
            let key = node.parse::<u32>().unwrap();
            // create connection between node and each neighbor
            for value in values.split(',').map(|x| x.parse::<u32>().unwrap()) {
                create_connection(&mut graph, key, value);
                create_connection(&mut graph, value, key);
            }
        }
    }

    Ok(graph)
}

fn create_connection(graph: &mut Graph, key: u32, value: u32) {
    // create new entry if key has not been seen
    if !graph.contains_key(&key) {
        graph.insert(key, HashSet::new());
    }
    // update connections
    graph.get_mut(&key).unwrap().insert(value);
}

fn find_corners(graph: &Graph) -> Vec<u32> {
    graph
        .keys()
        .filter(|x| graph[*x].len() == 2)
        .cloned()
        .collect()
}

fn find_center(graph: &Graph, corner: u32) -> u32 {
    let center_distance = graph.len().isqrt() / 2;
    let mut current_node = corner;
    let mut previous_nodes: Option<(u32, u32)> = None;

    // compute diagonal node from corner node until we reach center
    for _ in 0..center_distance {
        // find next two unvisited corner nodes
        let adjacent_nodes: Vec<_> = graph
            .get(&current_node)
            .unwrap()
            .iter()
            .filter(|x| previous_nodes.map_or(true, |(a, b)| **x != a && **x != b))
            .copied()
            .collect();

        let a_nodes = &graph[&adjacent_nodes[0]];
        let b_nodes = &graph[&adjacent_nodes[1]];

        let new_corner: u32 = a_nodes
            .intersection(&b_nodes)
            .find(|x| **x != current_node)
            .copied()
            .unwrap();

        previous_nodes = Some((adjacent_nodes[0], adjacent_nodes[1]));
        current_node = new_corner;
    }

    current_node
}
