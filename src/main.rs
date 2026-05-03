use std::{array, clone, vec};

const VEC_BUFFER_LENGTH : usize = 32;
// width and height are measured in characters, not pixels
const GRAPH_HEIGHT : i32 = 24; 
const GRAPH_WIDTH : i32 = 64;

// as the tin says, the sequel to the original Vec. :3
struct Vec2 {
    x: f64,
    y: f64
}

impl Vec2 {
    /** Creates a new [Vec2] with 0,0 */
    fn _new() -> Vec2 {
        return Vec2 { x: 0f64, y: 0f64 }
    }
}

// physical position/point in a World
struct Point {
    vec: Vec2,
    char: char
}

/**
 * [World] document later brain is too eepy
 */
struct World {
    origin_x: i32,
    origin_y: i32,
    bounds_x: i32,
    bounds_y: i32,
    points: Vec<Point>
}

fn main() {
    // frambuffer, store the text for our frame here
    let mut buffer: String = String::new();
    // vectors of the actual wave being plotted
    let mut vector_array: [Vec<f64>; VEC_BUFFER_LENGTH] = array::from_fn(|_| vec![0f64, 0f64]);
    
    println!("Hello, world!");
    
    vector_array = compute_sine(vector_array, 4.5, 0.05, 2);

    println!("{}", buffer);

    print_buffer(vector_array);
}

fn create_grid() -> Vec<Vec<i32>> {
    return Vec::new();
}

// we can pass through a variable and set it by *magic*
fn compute_sine(mut vector_array: [Vec<f64>; VEC_BUFFER_LENGTH], a: f64, b: f64, coordinate_step: usize) -> [Vec<f64>; VEC_BUFFER_LENGTH] {

    // keep this in mind
    // y=\ a\ \sin\left(\frac{x}{b}\right)
    // aka
    // /y/ = var1 * sin(x/var2)

    // iterating over the x value gets us the y value solved

    for x in (0..VEC_BUFFER_LENGTH).step_by(coordinate_step) {

        // yep this looks reasonable to me
        // this gives us the y value based on the x provided by the iterator

        let y = a*f64::sin((x as f64).div_euclid(b));

        vector_array[x] = vec![x as f64, y]

    }
    
    println!("{:?}", vector_array);

    //vector_array[0] = vec![1f64, 1f64];

    return (vector_array);
}

// ignore 0.0,0.0 coordinates, but always put a point on 0.0,0.0 by default

fn print_buffer(vector_array: [Vec<f64>; VEC_BUFFER_LENGTH]) {
    // OK NOT THIS LMFAO

    // clone the array and then remove entries as they are iterated through, making it exponentially faster the longer it runs


    let cloned_vector_array = vector_array.clone();


    // - iterate across the height slices of the entire "window" (the `y` coordinate)
    // |  - iteratate across the width of every height slice (the `x` coordinate)
    // |     - iterate over every point we have precomputed to see if any match the current coordinate
    // |        - IF a coordinate matches, replace with `x`. otherwise, replace with ` `.
    // - WHEN the height slice increments, print a newline 
    for height in 0..GRAPH_HEIGHT {
        for width in 0..GRAPH_WIDTH {
            for point in 0..VEC_BUFFER_LENGTH {

                cloned_vector_array[point][0]; // x (width) coordinate
                cloned_vector_array[point][1]; // y (height) coordinate

                if cloned_vector_array[point][0] as i32 == 0 {
                    continue;
                }

                if cloned_vector_array[point][1] as i32 == height &&
                cloned_vector_array[point][0] as i32 == width {

                    print!("x");

                } else {

                    print!("o");

                }
            }
        }

        println!();
    }

    // AHA! it keeps RE printing the old points! now, how do we stop this....
    // COORDINATE SYSTEM AND SCREENSPACE TIME BABY




    /*for point in 0..VEC_BUFFER_LENGTH {
        for height in 0..GRAPH_HEIGHT {
            for width in 0..GRAPH_WIDTH {
        
                if cloned_vector_array[point][0] as i32 == 0 {continue}

                if cloned_vector_array[point][1] as i32 != height &&
                cloned_vector_array[point][0] as i32 != width {
                    print!(" ");
                    continue //'height_iter; // continue iteration
                }

                print!("x");
                continue //'vec_iter
            }

            println!();
        }
    }*/

    // ordering: print horizontal first
    // then stack vertically
    // check horizontal for points to be drawn on every pass
    /*for point in 0..VEC_BUFFER_LENGTH {
        for height in 0..GRAPH_HEIGHT {
            for width in 0..GRAPH_WIDTH {
                // vector array first element is width,
                // second element is height

                // check and see if we're even on the same height, use rounding    
                if vector_array[point][1] as i32 != height {
                    print!(" ");
                    continue; // continue iteration
                }

                if vector_array[point][0] as i32 != width {
                    print!(" ");
                    continue; // continue iteration
                }
                
                // and if both of those pass, then we get onto this!
                print!("X")
            }

            println!()
        }
    }*/
}

