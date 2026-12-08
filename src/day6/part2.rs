use std::collections::{HashMap, HashSet, VecDeque};

type Point = (i32, i32);
type Graph<'a> = HashMap<&'a str, HashSet<&'a str>>;

/// Lê o manual e monta o grafo, registrando os dois sentidos de cada fio.
fn parse_graph(input: &str) -> Graph<'_> {
    let mut graph: Graph = HashMap::new();

    for line in input.lines() {
        let Some((light, connection_list)) = line.trim().split_once('-') else {
            continue;
        };

        for neighbor in connection_list.split(',').map(str::trim) {
            graph.entry(light).or_default().insert(neighbor);
            graph.entry(neighbor).or_default().insert(light);
        }
    }

    graph
}

/// Distância (em fios) de `start` até cada luz.
fn bfs_distances<'a>(graph: &Graph<'a>, start: &'a str) -> HashMap<&'a str, i32> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);

    while let Some(node) = queue.pop_front() {
        let d = dist[node];
        for &neighbor in &graph[node] {
            if !dist.contains_key(neighbor) {
                dist.insert(neighbor, d + 1);
                queue.push_back(neighbor);
            }
        }
    }

    dist
}

/// Dá um (x, y) a cada luz, numa orientação qualquer.
fn local_coordinates<'a>(graph: &Graph<'a>) -> HashMap<&'a str, Point> {
    let n = graph.len().isqrt() as i32; // lado da grade

    // cantos = luzes com 2 vizinhos
    let corners: Vec<&str> = graph
        .iter()
        .filter(|(_, conns)| conns.len() == 2)
        .map(|(&light, _)| light)
        .collect();

    let a = corners[0];
    let dist_a = bfs_distances(graph, a);

    // um canto vizinho de `a` (a N-1 passos), não o canto oposto
    let b = *corners
        .iter()
        .find(|&&c| dist_a[c] == n - 1)
        .expect("a grade precisa ter um canto vizinho");
    let dist_b = bfs_distances(graph, b);

    graph
        .keys()
        .map(|&light| {
            let (da, db) = (dist_a[light], dist_b[light]);
            let x = (da - db + n - 1) / 2;
            let y = da - x;
            (light, (x, y))
        })
        .collect()
}

/// As 8 formas de girar/espelhar um quadrado.
fn transform(k: usize, (x, y): Point) -> Point {
    match k {
        0 => (x, y),
        1 => (-y, x),
        2 => (-x, -y),
        3 => (y, -x),
        4 => (-x, y),
        5 => (x, -y),
        6 => (y, x),
        7 => (-y, -x),
        _ => unreachable!("só existem 8 orientações"),
    }
}

/// Acha a orientação + deslocamento que leva as luzes de referência aos
/// alvos, e devolve onde `query` fica nessa orientação.
fn locate(local: &HashMap<&str, Point>, anchors: &[(&str, Point)], query: &str) -> Option<Point> {
    (0..8).find_map(|k| {
        let (first_id, first_target) = anchors[0];
        let moved = transform(k, local[first_id]);
        let offset = (first_target.0 - moved.0, first_target.1 - moved.1);

        let place = |id: &str| {
            let p = transform(k, local[id]);
            (p.0 + offset.0, p.1 + offset.1)
        };

        if anchors.iter().all(|&(id, target)| place(id) == target) {
            Some(place(query))
        } else {
            None
        }
    })
}

pub fn solve(input: &str)->String{
    let anchors = [("1", (47, 30)), ("2", (29, 59)), ("3", (56, 35))];
    let graph = parse_graph(input);
    let local = local_coordinates(&graph);
    let (x, y)
     =locate(&local, &anchors, "2026").expect("nenhuma orientação encaixa nas luzes de referência");
    return format!("{x},{y}");
}