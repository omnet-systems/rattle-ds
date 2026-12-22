//! When can each task of a project start, what can go on at the same time, and what must not be late?
//!
//! 1. `topological_sort` puts the tasks in an order in which each comes after all that it needs.
//! 2. Along that order, and back along `Graph::reversed`, each task gets its earliest and its latest first day.
//! 3. `bfs` finds all that has to wait if one task is late.
//! 4. `strong_components` shows which tasks wait for each other if somebody adds a dependency by mistake.

use rattle_ds::bfs::steps_from;
use rattle_ds::graph::Graph;
use rattle_ds::strong_components::strong_components;
use rattle_ds::topological_sort::topological_sort;

fn main() {
    // How many days each task takes, and the tasks that it needs first.
    let tasks: [(&str, u64, &[usize]); 9] = [
        ("plans", 5, &[]),
        ("permit", 10, &[0]),
        ("foundation", 6, &[1]),
        ("walls", 8, &[2]),
        ("roof", 4, &[3]),
        ("wiring", 5, &[3]),
        ("windows", 3, &[3]),
        ("garden", 7, &[2]),
        ("painting", 4, &[4, 5, 6]),
    ];

    let mut edges = Vec::new();
    for (task, &(_, _, needs)) in tasks.iter().enumerate() {
        for &before in needs {
            edges.push((before, task, 0));
        }
    }
    let graph = Graph::from_edges(tasks.len(), &edges);
    let Some(order) = topological_sort(&graph) else {
        println!("some tasks wait for each other");
        return;
    };

    // The first day on which a task can start, and how many others have to be done one after another before it.
    let mut start = vec![0; tasks.len()];
    let mut stage = vec![0; tasks.len()];
    for &task in &order {
        for &(next, _) in graph.arcs(task) {
            start[next] = start[next].max(start[task] + tasks[task].1);
            stage[next] = stage[next].max(stage[task] + 1);
        }
    }
    let days = (0..tasks.len()).map(|task| start[task] + tasks[task].1).max().unwrap_or(0);
    println!("the project takes {days} days");

    for number in 0..=stage.iter().copied().max().unwrap_or(0) {
        let names: Vec<&str> = (0..tasks.len()).filter(|&task| stage[task] == number).map(|task| tasks[task].0).collect();
        println!("stage {}: {}", number + 1, names.join(", "));
    }

    // The last day on which a task can end, going back from the end of the project.
    let needs = graph.reversed();
    let mut end = vec![days; tasks.len()];
    for &task in order.iter().rev() {
        for &(before, _) in needs.arcs(task) {
            end[before] = end[before].min(end[task] - tasks[task].1);
        }
    }
    for &task in &order {
        let (name, takes, _) = tasks[task];
        let spare = end[task] - takes - start[task];
        let note = if spare == 0 { "must be on time".to_string() } else { format!("days to spare: {spare}") };
        println!("day {:2} to {:2}: {name}, {note}", start[task], start[task] + takes);
    }

    let late = 3;
    let waits: Vec<&str> = steps_from(&graph, late)
        .iter()
        .enumerate()
        .filter(|&(task, steps)| steps.is_some() && task != late)
        .map(|(task, _)| tasks[task].0)
        .collect();
    println!("waiting for the {}: {}", tasks[late].0, waits.join(", "));

    // The mistake: the foundation now needs the roof.
    edges.push((4, 2, 0));
    let wrong = Graph::from_edges(tasks.len(), &edges);
    if topological_sort(&wrong).is_none() {
        let group = strong_components(&wrong);
        for first in 0..tasks.len() {
            let members: Vec<&str> = (first..tasks.len()).filter(|&task| group[task] == group[first]).map(|task| tasks[task].0).collect();
            if members.len() > 1 && !group[..first].contains(&group[first]) {
                println!("with the mistake, these wait for each other: {}", members.join(", "));
            }
        }
    }
}
