use macroquad::prelude::*;
use std::io;
use meval::Expr;

#[macroquad::main("Function Plotter")]
async fn main() {
    println!("Enter a function of x (e.g., x^2 + 6*x + 2):");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let input = input.trim();

    // Translate the input into a meval expression
    let expr = match input.parse::<Expr>() {
        Ok(expr) => expr,
        Err(_) => {
            println!("Failed to parse the function. Please ensure it is valid.");
            return;
        }
    };
    println!("Plotting the function: {:?}", expr);

    // Define the window function boundaries
    let x_min = -25.0;
    let x_max = 25.0;
    let y_min = -25.0;
    let y_max = 25.0;
    let width = screen_width();
    let height = screen_height();

    // macroquad UI
    loop {
        clear_background(WHITE);
        // Draw the grid first
        draw_grid(x_min, x_max, y_min, y_max, width, height);
        // Draw the function
        draw_function(&expr, x_min, x_max, y_min, y_max, width, height);
        next_frame().await;
    }
}

fn draw_grid(x_min: f32, x_max: f32, y_min: f32, y_max: f32, width: f32, height: f32) {
    // Vertical grid lines
    let x_step = (x_max - x_min) / 20.0; // 20 vertical lines
    for i in 0..=20 {
        let x = x_min + i as f32 * x_step;
        let screen_x = map_range(x, x_min, x_max, 0.0, width);
        draw_line(screen_x, 0.0, screen_x, height, 1.0, LIGHTGRAY);
    }

    // Horizontal grid lines
    let y_step = (y_max - y_min) / 20.0; // 20 horizontal lines
    for i in 0..=20 {
        let y = y_min + i as f32 * y_step;
        let screen_y = map_range(y, y_min, y_max, height, 0.0);
        draw_line(0.0, screen_y, width, screen_y, 1.0, LIGHTGRAY);
    }

    // Draw axes (x and y axis)
    // X-axis (y = 0)
    if y_min <= 0.0 && y_max >= 0.0 {
        let axis_y = map_range(0.0, y_min, y_max, height, 0.0);
        draw_line(0.0, axis_y, width, axis_y, 2.0, BLACK);
    }

    // Y-axis (x = 0)
    if x_min <= 0.0 && x_max >= 0.0 {
        let axis_x = map_range(0.0, x_min, x_max, 0.0, width);
        draw_line(axis_x, 0.0, axis_x, height, 2.0, BLACK);
    }
}


fn draw_function(
    expr: &Expr,
    x_min: f32,
    x_max: f32,
    y_min: f32,
    y_max: f32,
    width: f32,
    height: f32,
) {
    let step = (x_max - x_min) / width;

    let mut prev_point = None;

    for i in 0..(width as usize) {
        let x = x_min + i as f32 * step; 
        let y = match expr.eval_with_context(&[("x", x as f64)]) {
            Ok(val) => val as f32,
            Err(_) => continue,
        };

        let screen_x = map_range(x, x_min, x_max, 0.0, width);
        let screen_y = map_range(y, y_min, y_max, height, 0.0);

        if let Some((prev_x, prev_y)) = prev_point {
            draw_line(prev_x, prev_y, screen_x, screen_y, 2.0, RED);
        }

        prev_point = Some((screen_x, screen_y));
    }
}

fn map_range(value: f32, in_min: f32, in_max: f32, out_min: f32, out_max: f32) -> f32 {
    (value - in_min) / (in_max - in_min) * (out_max - out_min) + out_min
}

