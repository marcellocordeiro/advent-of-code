struct Guide {
    instructions: String,
    nodes: Vec<Node>,
}

struct Node {
    from: String,
    to_l: String,
    to_r: String,
}

fn parse_input(input: &str) -> Guide {
    let (instructions, nodes) = input.trim().split_once("\n\n").unwrap();

    let instructions = instructions.to_owned();

    let nodes = nodes
        .lines()
        .map(|node| {
            let (key, value) = node.split_once(" = ").unwrap();

            let key = key.to_owned();
            let value = {
                let (l, r) = value[1..(value.len() - 1)].split_once(", ").unwrap();

                let l = l.to_owned();
                let r = r.to_owned();

                (l, r)
            };

            Node {
                from: key,
                to_l: value.0,
                to_r: value.1,
            }
        })
        .collect();

    Guide {
        instructions,
        nodes,
    }
}

pub mod part1;
pub mod part2;

#[path = "../../../inputs/year2023/day08/mod.rs"]
pub mod inputs;
