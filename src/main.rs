
use rand::prelude::*;
use rand::thread_rng;

struct Env {
    n_spots: usize,
    walk_cost: f64,
    move_cost: f64,
    dist: Vec<f64>, // distance per spot index
}

impl Env {
    fn step(&self, cur_spot: usize, action: Option<usize>) -> (usize, f64) {
        let mut new_spot = cur_spot;
        let mut cost = self.dist[cur_spot] * self.walk_cost;
        if let Some(j) = action {
            new_spot = j;
            cost += self.move_cost;
        }
        (new_spot, cost)
    }
}

// Threshold policy: move if expected saved cost > move_cost
fn should_move(dist_cur: f64, dist_new: f64, walk_cost: f64, expected_uses: f64, move_cost: f64) -> bool {
    (dist_cur - dist_new).max(0.0) * walk_cost * expected_uses > move_cost
}

fn main() {
    // Parameters
    let n_spots = 5;
    let walk_cost = 1.0;
    let move_cost = 5.0;
    let dist: Vec<f64> = (0..n_spots).map(|i| (i as f64) * 10.0).collect();
    let expected_uses = 2.0; // e.g., how many times you'll walk to the car before leaving
    let n_steps = 10;

    let env = Env { n_spots, walk_cost, move_cost, dist };
    let mut rng = thread_rng();

    // Initial state: start at the furthest spot
    let mut cur_spot = n_spots - 1;
    let mut total_cost = 0.0;

    println!("Step | Spot | Action | Cost | Total Cost");
    println!("----------------------------------------");

    for t in 0..n_steps {
        // Simulate which spots are available (randomly, except current)
        let mut available: Vec<usize> = (0..n_spots).filter(|&i| i != cur_spot && rng.gen_bool(0.3)).collect();
        available.push(cur_spot); // always can stay
        available.sort();

        // Policy: threshold (move to closest available if worth it)
        let mut action = None;
        let mut action_str = "stay";
        if let Some(&best) = available.iter().min() {
            if best != cur_spot && should_move(env.dist[cur_spot], env.dist[best], walk_cost, expected_uses, move_cost) {
                action = Some(best);
                action_str = "move";
            }
        }

        let (new_spot, cost) = env.step(cur_spot, action);
        total_cost += cost;
        println!("{:>4} | {:>4} | {:>6} | {:>6.2} | {:>10.2}", t, cur_spot, action_str, cost, total_cost);
        cur_spot = new_spot;
    }

    println!("\nSimulation finished. Total cost: {:.2}", total_cost);
}
