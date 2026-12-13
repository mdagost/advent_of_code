use anyhow::{Result};
use aoc_runner_derive::{aoc, aoc_generator};
use std::collections::{HashMap, HashSet};


#[aoc_generator(day6)]
fn input_generator(input: &str) -> Result<HashMap<String, Vec<String>>> {
	let mut edges: HashMap<String, Vec<String>> = HashMap::new();

	input
	.lines()
	.flat_map(|line| {
		let (n, other) = line.split_once('-').unwrap();
		other.split(',').map(move |o| (n, o))
	})
	.for_each(|(n, o)| {
		edges.entry(n.to_string()).or_default().push(o.to_string());
		edges.entry(o.to_string()).or_default().push(n.to_string());
	});
	Ok(edges)
}

#[derive(Clone, Debug)]
struct Node {
	x: Option<i32>,
	y: Option<i32>
}

impl Node {
	fn shift(&mut self, sx: i32, sy: i32) {
		if let Some(x) = self.x {
			self.x = Some(x + sx);
		}

		if let Some(y) = self.y {
			self.y = Some(y + sy);
		}
	}
}

fn get_outer_layer_ids(edges: &HashMap<String, Vec<String>>) -> Vec<String> {
	let mut nodes: Vec<String> = Vec::new();
	for (node, others) in edges {
		if others.len() < 4 {
			nodes.push(node.to_owned());
		}
	}
	nodes
}

fn get_corner_ids(edges: &HashMap<String, Vec<String>>) -> Vec<String> {
	let mut nodes: Vec<String> = Vec::new();
	for (node, others) in edges {
		if others.len() == 2 {
			nodes.push(node.to_owned());
		}
	}
	nodes
}

fn get_non_outer_neighbors(edges: &HashMap<String, Vec<String>>, outer: &HashSet<String>,
    id: &str,
) -> Vec<String> {
    edges
    .get(id)
    .into_iter()
    .flatten()
    .filter(|n| !outer.contains(*n))
    .cloned()
    .collect()
}

fn prune_edges(edges: &mut HashMap<String, Vec<String>>, to_prune: Vec<String>) {
	for p in to_prune {
		let Some(others) = edges.remove(&p) else { continue };
		for o in others {
			if let Some(reversed) = edges.get_mut(&o) {
				reversed.retain(|n| *n != p);
			}
		}
	}
}

fn update_node(nodes: &mut HashMap<String, Node>, id: &str, x: Option<i32>, y: Option<i32>) {
	let node = nodes.get_mut(id).expect("node shuld be there");
	if x.is_some() {
		node.x = x;
	}
	if y.is_some() {
		node.y = y;
	}
}

fn place_inner(
    nodes: &mut HashMap<String, Node>,
    edges: &HashMap<String, Vec<String>>,
    outer: &HashSet<String>,
    id: &str,
    x: i32,
    y: i32,
) {
    let inner = get_non_outer_neighbors(edges, outer, id);
    let [inner_id] = inner.as_slice() else {
        panic!("{} should have exactly 1 non-outer neighbor, got {}", id, inner.len());
    };
    nodes.insert(
        inner_id.clone(),
        Node { x: Some(x), y: Some(y) },
    );
}

fn orient(
    nodes: &HashMap<String, Node>,
    swap_xy: bool,
    h: i32,
    v: i32,
) -> HashMap<String, Node> {
    nodes
    .iter()
    .map(|(id, n)| {
        let (x, y) = (n.x.unwrap(), n.y.unwrap());
        let (x, y) = if swap_xy { (y, x) } else { (x, y) };
        let mut n = n.clone();
        n.x = Some(x * h);
        n.y = Some(y * v);
        (id.clone(), n)
    })
    .collect()
}

#[aoc(day6, part1)]
fn part1(input: &HashMap<String, Vec<String>>) -> i32 {
	let mut edges: HashMap<String, Vec<String>> = input.clone();

	while edges.len() > 1 {
		let outer = get_outer_layer_ids(&edges);
		prune_edges(&mut edges, outer);
	}
	edges.keys().next().unwrap().parse::<i32>().unwrap()
}

#[aoc(day6, part2)]
fn part2(input: &HashMap<String, Vec<String>>) -> i32 {
	let mut edges: HashMap<String, Vec<String>> = input.clone();

	let mut nodes: HashMap<String, Node> = get_outer_layer_ids(&edges)
		.into_iter()
		.map(|n| (n.clone(), Node { x: None, y: None }))
		.collect();

	// ---- ring 0: walk the outer layer from a corner to assign coordinates ----
	let corners = get_corner_ids(&edges);
	let corner_id = corners[0].clone();
	let all_corners: HashSet<String> = corners.into_iter().collect();

	update_node(&mut nodes, &corner_id, Some(0), Some(0));

	let [n1_id, _] = edges.get(&corner_id).expect("corner not in edges").as_slice() else {
		panic!("corner {} should have exactly 2 edges", corner_id);
	};

	let mut prev = corner_id.clone();
	let mut cur = n1_id.clone();
	let (mut x, mut y) = (-1, 0); // first step: left
	let (mut dx, mut dy) = (-1, 0);

	while cur != corner_id {
		update_node(&mut nodes, &cur, Some(x), Some(y));

		// turn clockwise at each corner: left -> up -> right -> down
		if all_corners.contains(&cur) {
			(dx, dy) = (dy, -dx);
		}

		let next = edges[&cur]
			.iter()
			.find(|id| **id != prev && nodes.contains_key(*id))
			.expect("walk hit a dead end")
			.clone();

		prev = cur;
		cur = next;
		x += dx;
		y += dy;
	}

	// ---- peel layer by layer: place the next ring from the current one ----
	while edges.len() > 1 {
		let outer: HashSet<String> = get_outer_layer_ids(&edges).into_iter().collect();

		// bounding box of this ring (all of its nodes are already placed)
		let xs: Vec<i32> = outer.iter().map(|id| nodes[id].x.unwrap()).collect();
		let ys: Vec<i32> = outer.iter().map(|id| nodes[id].y.unwrap()).collect();
		let (min_x, max_x) = (*xs.iter().min().unwrap(), *xs.iter().max().unwrap());
		let (min_y, max_y) = (*ys.iter().min().unwrap(), *ys.iter().max().unwrap());

		for id in &outer {
			let (x, y) = (nodes[id].x.unwrap(), nodes[id].y.unwrap());

			// corners get their diagonal neighbor placed by the edge nodes beside them
			let on_x_side = x == min_x || x == max_x;
			let on_y_side = y == min_y || y == max_y;
			if on_x_side && on_y_side {
				continue;
			}

			// step one cell toward the inside of the ring
			let (ix, iy) = if x == min_x {
				(x + 1, y)
			} else if x == max_x {
				(x - 1, y)
			} else if y == min_y {
				(x, y + 1)
			} else {
				(x, y - 1)
			};
			place_inner(&mut nodes, &edges, &outer, id, ix, iy);
		}

		prune_edges(&mut edges, outer.into_iter().collect());
	}

	for swap_xy in [false, true] {
    	for h in [1, -1] {
        	for v in [1, -1] {
            	let oriented = orient(&nodes, swap_xy, h, v);
				let mut n1 = oriented["1"].clone();
				let mut n2 = oriented["2"].clone();
				let mut n3 = oriented["3"].clone();
				let mut n2026 = oriented["2026"].clone();

				let x_offset = 47 - n1.x.unwrap();
				let y_offset = 30 - n1.y.unwrap();

				n1.shift(x_offset, y_offset);
				n2.shift(x_offset, y_offset);
				n3.shift(x_offset, y_offset);
				n2026.shift(x_offset, y_offset);

				println!("1: {:?} => {:?}", oriented["1"], n1);
				println!("1: {:?} => {:?}", oriented["2"], n2);
				println!("1: {:?} => {:?}", oriented["3"], n3);
				println!("1: {:?} => {:?}", oriented["2026"], n2026);
				println!("\n");
        }
    }
}

	

	10
}

#[cfg(test)]
mod tests {
    #[test]
    fn sample1() {
	assert!(true);
    }

}
