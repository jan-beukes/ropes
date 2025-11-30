#![allow(dead_code)]
use macroquad::prelude::*;

const PARTICLE_SPREAD: f32 = 14.0;
const GRAVITY: f32 = 900.0;

const JAKOBSEN_ITERATIONS: usize = 30;

#[derive(Copy, Clone)]
struct Particle {
    position: Vec2,
    prev_position: Vec2,
    accel: Vec2,
}

struct Rope {
    origin: Vec2,
    length: f32,
    particles: Vec<Particle>,
    texture: Texture2D,
    color: Color,
}

impl Rope {
    fn new(origin: Vec2, length: f32, texture: Texture2D, color: Color) -> Self {
        let mut particles = Vec::new();
        let particle_count = (length / PARTICLE_SPREAD) as usize;
        for i in 1..particle_count {
            let position = Vec2::new(origin.x, origin.y + (i as f32)*PARTICLE_SPREAD);
            particles.push(Particle{
                position: position,
                prev_position: position,
                accel: Vec2::new(0.0, GRAVITY),
            });
        }

        Self {
            origin,
            length,
            particles,
            texture,
            color,
        }
    }

    fn simulate(&mut self, dt: f32) {
        // update positions with verlet
        for p in &mut self.particles {
            let pos = p.position;
            p.position = 2.0*p.position - p.prev_position + p.accel*(dt*dt);
            p.prev_position = pos;
        }

        fn relax_constraint(p1: Vec2, p2: Vec2, distance: f32, weight: f32) -> (Vec2, Vec2) {
            assert!(0.0 <= weight && weight <= 1.0);
            let dir = (p2 - p1).normalize();
            let delta_d = p1.distance(p2) - distance;
            let p1_next = p1 + dir * (1.0 - weight)*delta_d;
            let p2_next = p2 - dir * weight*delta_d;
            (p1_next, p2_next)
        }

        // constrain particles
        for _ in 0..JAKOBSEN_ITERATIONS {
            // first particle interacts with fixed origin
            (_, self.particles[0].position) = 
                relax_constraint(self.origin, self.particles[0].position, self.diameter(), 1.0);
            for i in 1..self.particles.len() {
                let pos1 = self.particles[i-1].position;
                let pos2 = self.particles[i].position;
                (self.particles[i-1].position, self.particles[i].position) = 
                    relax_constraint(pos1, pos2, self.diameter(), 0.5);
            }
        }
    }

    fn diameter(&self) -> f32 {
        self.length / self.particles.len() as f32
    }

    fn draw(&self, debug_draw: bool) {
        const LINE_WIDTH: f32 = 8.0;

        let mouse_pos = Vec2::new(mouse_position().0, mouse_position().1);

        let color = if debug_draw { self.color } else { BROWN };
        if self.origin.distance(mouse_pos) < self.diameter() {
            draw_circle(self.origin.x, self.origin.y, self.diameter() + LINE_WIDTH, color);
        } else {
            draw_circle_lines(self.origin.x, self.origin.y, self.diameter(), LINE_WIDTH, color);
        }

        if debug_draw {
            for i in 1..self.particles.len() {
                let (a, b) = (self.particles[i-1], self.particles[i]);
                draw_line(a.position.x, a.position.y, b.position.x, b.position.y, LINE_WIDTH,
                    self.color);
            }
            for particle in &self.particles {
                draw_circle(particle.position.x, particle.position.y, self.diameter()/3.0, RED);
            }
        } else {
            for i in 1..self.particles.len() {
                let (a, b) = (self.particles[i-1], self.particles[i]);
                let dir = b.position - a.position;
                let dest_size = Vec2::new(0.1*self.texture.width(), dir.length());
                draw_texture_ex(&self.texture,
                    a.position.x - 0.5*dest_size.x,
                    a.position.y,
                    WHITE,
                    DrawTextureParams {
                        rotation: dir.to_angle() - 0.5*std::f32::consts::PI,
                        dest_size: Some(dest_size),
                        pivot: Some(a.position),
                        ..Default::default()
                    });
            }
        }
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "rope".to_string(),
        window_width: 1280,
        window_height: 720,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let origin = Vec2::new(screen_width()/2.0, 100.0);

    let texture = load_texture("rope.png").await.unwrap();
    let mut rope = Rope::new(origin, 400.0, texture, PURPLE);
    let mut rope_held = false;
    let mut debug_draw = false;
    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        let mouse_pos = Vec2::new(mouse_position().0, mouse_position().1);
        if is_mouse_button_down(MouseButton::Left) {
            if rope_held {
                rope.origin = mouse_pos;
            } else if rope.origin.distance(mouse_pos) < rope.diameter() {
                rope_held = true;
            }
        } else {
            rope_held = false;
        }

        if is_key_pressed(KeyCode::Space) {
            debug_draw = !debug_draw;
        }

        let dt = get_frame_time();

        rope.simulate(dt);

        clear_background(Color::from_hex(0xff1a1a1a));
        rope.draw(debug_draw);
        next_frame().await
    }
}
