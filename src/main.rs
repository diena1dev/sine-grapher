use std::{array, clone, cmp::Ordering, ops::{Div, Mul}, vec};

const VEC_BUFFER_LENGTH : usize = 140;
// width and height are measured in characters, not pixels

// as the tin says, the sequel to the original Vec. :3

struct Vec2 {
    x: f64,
    y: f64
}

impl Vec2 {
    /** Creates a new [Vec2] with 0,0 */
    fn new() -> Self {
        return Self { x: 0f64, y: 0f64 }
    }

    fn clone(&self) -> Self {
        return Self { x: self.x, y: self.y }
    }
}

impl Eq for Vec2 {}

impl PartialEq for Vec2 {
    fn eq(&self, other: &Vec2) -> bool {
        
        if self.x == other.x &&
        self.y == other.y {
            return true
        } else {
            return false;
        }
    
    }
}

// THIS USES VECTOR MAGNITUDE!
impl Ord for Vec2 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {

        // if the x AND y values are both smaller, then it is less
        // if they are unequal? fucking explode, how do you quantify a vector being LESS?

        // disregard, we have magnitude for this:
        // sqrt{x^2+y^2}
        // it still feels wrong, but it will do for now, unless something breaks.

        let magnitude_self = (self.x.powi(2)+self.y.powi(2)).sqrt();
        let magnitude_other = (other.x.powi(2)+other.y.powi(2)).sqrt();

        if magnitude_self < magnitude_other  {
            Ordering::Less
        } else if magnitude_self > magnitude_other {
            Ordering::Greater
        } else {
            Ordering::Equal
        }

    }
}

impl PartialOrd for Vec2 {
    fn partial_cmp(&self, other: &Vec2) -> Option<std::cmp::Ordering> {
    
        // no fucking clue what this does, since it seemingly just uses the impled Ord....
        Some(self.cmp(other))
    
    }
}

// physical position/point in a World. if more data is needed, add to this struct
struct Point {
    vec: Vec2,
    char: char
}

impl Point {
    // create a new point with a zeroed vector and an empty char
    fn new() -> Self {
        return Point { vec: Vec2::new(), char: ' ' }
    }

    // update the stored Vec2
    fn set_vec(&self, vec: Vec2) -> Self {
        return Point { vec, char: self.char }
    }

    fn copy(&self) -> Self {
        return Self { vec: self.vec.clone(), char: self.char }
    }
}

impl Eq for Point {}

impl PartialEq for Point {
    fn eq(&self, other: &Point) -> bool {
        
        if self.vec == other.vec &&
        self.char == other.char {
            return true
        } else {
            return false;
        }
    
    }
}

impl Ord for Point {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {

        if self.vec < other.vec {
            Ordering::Less
        } else if self.vec > other.vec {
            Ordering::Greater
        } else {
            Ordering::Equal
        }

    }
}

impl PartialOrd for Point {
    fn partial_cmp(&self, other: &Point) -> Option<std::cmp::Ordering> {
    
        // no fucking clue what this does, since it seemingly just uses the impled Ord....
        Some(self.cmp(other))
    
    }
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

// need function to
// set point
// modify point
// remove point
// draw frame
impl World {

    /**
     *   Adds a point to the `points` Array, checking the [World] bounds.
     *   Returns `self` if successful, `false` if the operation fails.
     */
    fn add_point(mut self, point: Point) -> Result<Self, bool> {

        // validate that our coordinates are within the range provided by the world
        let point_x: i32 = point.vec.x as i32;

        if self.origin_x > point_x &&
        self.bounds_x < point_x {
            return Err(false)
        }

        let point_y: i32 = point.vec.y as i32;

        if self.origin_y > point_y &&
        self.bounds_y < point_y {
            return Err(false)
        }

        // add point to our Points Vec
        self.points.push(point);
        return Ok(self)

    }

    /**
     *   Adds a collection of points to the `points` Array, checking the [World] bounds for each point in the provided `Vec`.
     *   Returns `self` if all points are added, `false` if any point is not within the world bounds, along with cancelling all point add operations.
     */
    fn add_point_vec(mut self, points: Vec<Point>) -> Result<Self, bool> {

        // used to guarantee that all added Points are within the world bounds
        let mut cached_points: Vec<Point> = Vec::new();

        for point in points {

            // validate that our coordinates are within the range provided by the world
            let point_x: i32 = point.vec.x as i32;

            if self.origin_x > point_x &&
            self.bounds_x < point_x {
                return Err(false)
            }

            let point_y: i32 = point.vec.y as i32;

            if self.origin_y > point_y &&
            self.bounds_y < point_y {
                return Err(false)
            }

            // add point to our cached Points Vec
            cached_points.push(point);
            continue;

        }

        // add cached Points to main points if all within bounds
        for point in cached_points {
            self.points.push(point);
        }

        // if all points are added, return true
        return Ok(self);

    }

    /**
     *   Removes the point closest to the provided Vec2.
     *   Takes the approximate Vec2 to remove the point at and the distance around the Vec2 to search for points.
     *   If multiple points are found in the searched radius, only the nearest point will be removed.
     *   Returns `self` if successful, `false` if the operation fails.
     * 
     *   This function is very slow and should be completely rewritten.
     *   Unfortunately, that would also require an architectual rewrite of the current [World] system.
     *   Because of this, the horrors shall prevail
     */
    fn remove_point(mut self, point_vec2: Vec2, search_radius: i32) -> Result<Self, bool> {

        // what i call a cache:
        let mut nearby_points: Vec<&Point> = Vec::new();
        let mut nearby_points_world_index: Vec<usize> = Vec::new();

        // iterate over every point in our array, checking if the distance between the `point_vec2` and the iterated point is within the provided `search_radius`
        for point in 0..self.points.len() {
            let indexed_point = self.points.get(point).expect("Point at index {point} invalid.");

            // remember:
            // dist = sqrt(( x2-x1 )^2 + ( y2-y1 )^2)

            let dist = (
                (point_vec2.x-indexed_point.vec.x).powi(2)+
                (point_vec2.y-indexed_point.vec.y).powi(2)
            ).sqrt();

            // if our point is within the search radius, add to our nearby points and nearby points index arrays.
            if dist as i32 <= search_radius {
                nearby_points.push(indexed_point);
                nearby_points_world_index.push(point);
            }

        }

        // if we only have one nearby point, remove it. otherwise, find the closest point and then remove it.
        if nearby_points.len() == 1 {
            self.points.swap_remove(nearby_points_world_index[0]);
        } else {

            // surely this will cause no issues whatsoever :3
            let min_value = nearby_points.iter().enumerate().min().expect("Min point locator failed.");
            self.points.swap_remove(min_value.0);

        }

        // everything succeeded!
        return Ok(self);

    }

    /**
     *   As it says on the tin, a debug/placeholder function for drawing our world with println.
     * 
     *   TODO: unicode braille characters between points to form a visible wave
     */
    fn debug_draw_frame(&self) {

        // we do not need to iterate over all stored points every single operation.
        // instead, we should pre-compute all points that will be not spaces and just replace them when we get to their position

        for y in self.origin_y..self.bounds_y {
            'x_iter: for x in self.origin_x..self.bounds_x {
                for point in &self.points {
                    if x == point.vec.x as i32 &&
                    y == point.vec.y as i32 {
                        print!("■");
                        continue 'x_iter;
                    }
                }

                //print!("•");
                print!(" ");

            }

            println!()
        }

    }

}

fn main() {

    println!("Hello, world!");

    // we can use somewhat reasonable coordinates for our first iteration
    let mut world = World {
        origin_x: -1,
        origin_y: -7,
        bounds_x: 150,
        bounds_y: 7,
        points: Vec::new()
    };

    let points = compute_sine(3, 3.45, 6.025);

    // i am absolutely sure that this is not how you do things, but who gives a shit
    world = world.add_point_vec(points).expect("Adding Point Vec failed.");
    world.debug_draw_frame();

}

fn compute_sine(coordinate_step: usize, a: f64, b: f64) -> Vec<Point> {

    // keep this in mind
    // y=\ a\ \sin\left(\frac{x}{b}\right)
    // aka
    // /y/ = var1 * sin(x/var2)

    // iterating over the x value gets us the y value solved

    let mut vector_buffer: Vec<Point> = Vec::new();

    for x in (0..VEC_BUFFER_LENGTH).step_by(coordinate_step) {

        // yep this looks reasonable to me
        // this gives us the y value based on the x provided by the iterator

        let y = a*f64::sin((x as f64).div(b));

        vector_buffer.push(
            Point {
                vec: Vec2 { x: x as f64, y: y },
                char: 'x'
            }
        );

    }
    
    //println!("{:?}", vector_buffer);

    return vector_buffer;

}
