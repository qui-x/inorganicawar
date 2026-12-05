use macroquad::prelude::*;

const NAVY: Color = Color::new(0.004, 0.043, 0.129, 1.0);
const VIOLET: Color = Color::new(0.514, 0.506, 1.0, 1.0);
const ORANGE: Color = Color::new(0.992, 0.584, 0.314, 1.0);

#[derive(Clone, Copy, PartialEq)]
enum Model { Dalton, Thomson, Rutherford, Bohr, Quantum }
impl Model {
    fn label(self) -> &'static str {
        match self {
            Self::Dalton => "01 / DALTON",
            Self::Thomson => "02 / THOMSON",
            Self::Rutherford => "03 / RUTHERFORD",
            Self::Bohr => "04 / BOHR",
            Self::Quantum => "05 / QUANTUM",
        }
    }
    fn next(self) -> Self {
        match self {
            Self::Dalton => Self::Thomson,
            Self::Thomson => Self::Rutherford,
            Self::Rutherford => Self::Bohr,
            Self::Bohr => Self::Quantum,
            Self::Quantum => Self::Dalton,
        }
    }
}
struct Orb { x: f32, y: f32, taken: bool }
fn window_conf() -> Conf {
    Conf { window_title: "SIGNAL//NULL — Atomic Evolution".to_owned(),
        window_width: 1280, window_height: 720, fullscreen: true, ..Default::default() }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut x = 150.0f32;
    let mut y = 480.0f32;
    let mut vy = 0.0f32;
    let mut grounded = true;
    let mut model = Model::Dalton;
    let mut score = 0u32;
    let mut energy = 100.0f32;
    let mut camera = 0.0f32;
    let mut pulse = 0.0f32;
    let mut orbs = (0..24).map(|i| Orb {
        x: 520.0 + i as f32 * 245.0,
        y: 390.0 - ((i * 37) % 150) as f32, taken: false
    }).collect::<Vec<_>>();

    loop {
        let dt = get_frame_time().min(0.033);
        let sw = screen_width();
        let sh = screen_height();
        let s = sh / 720.0;
        let floor = sh - 105.0 * s;
        if is_key_pressed(KeyCode::Escape) { break; }
        if (is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Up)) && grounded {
            vy = -620.0 * s; grounded = false;
        }
        if is_key_pressed(KeyCode::Tab) { model = model.next(); }
        if is_key_pressed(KeyCode::Z) { pulse = 0.22; }

        let mut axis = 0.0;
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) { axis -= 1.0; }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) { axis += 1.0; }
        for t in touches() {
            let p = t.position;
            if p.y < sh * 0.27 && p.x > sw * 0.78 && t.phase == TouchPhase::Started {
                model = model.next();
            } else if p.x < sw * 0.48 {
                axis = if p.x < sw * 0.24 { -1.0 } else { 1.0 };
            } else if t.phase == TouchPhase::Started && grounded {
                vy = -620.0 * s; grounded = false;
            }
        }

        x = (x + axis * 330.0 * s * dt).max(35.0 * s);
        vy += 1550.0 * s * dt;
        y += vy * dt;
        if y >= floor - 46.0 * s { y = floor - 46.0 * s; vy = 0.0; grounded = true; }
        camera = (x - sw * 0.30).max(0.0);
        energy = (energy - dt * 1.2).max(0.0);
        pulse = (pulse - dt).max(0.0);

        for orb in &mut orbs {
            if !orb.taken && (orb.x-x).abs() < 42.0*s && (orb.y-y).abs() < 52.0*s {
                orb.taken = true; score += 100; energy = (energy+12.0).min(100.0);
            }
        }

        clear_background(NAVY);
        for i in 0..18 {
            let gx = (i as f32*100.0 - (camera*0.22)%100.0)*s;
            draw_line(gx,0.0,gx,sh,1.0,Color::new(0.20,0.24,0.42,0.20));
        }
        for i in 0..8 {
            let gy = i as f32*sh/8.0;
            draw_line(0.0,gy,sw,gy,1.0,Color::new(0.20,0.24,0.42,0.18));
        }

        let cx = sw*0.78; let cy = sh*0.40;
        draw_circle(cx,cy,22.0*s,Color::new(0.98,0.36,0.10,0.24));
        draw_circle_lines(cx,cy,22.0*s,2.0*s,ORANGE);
        let rings = match model { Model::Dalton=>0, Model::Quantum=>1, _=>3 };
        for i in 0..rings {
            draw_ellipse_lines(cx,cy,95.0*s,38.0*s,i as f32*0.85,1.3*s,
                Color::new(0.51,0.50,1.0,0.42));
        }
        if model == Model::Quantum {
            for i in 0..42 {
                let a=i as f32*2.399; let r=(18+((i*17)%83)) as f32*s;
                draw_circle(cx+a.cos()*r,cy+a.sin()*r*0.62,2.0*s,
                    Color::new(0.51,0.50,1.0,0.25));
            }
        }

        draw_rectangle(0.0,floor,sw,sh-floor,Color::new(0.035,0.075,0.15,1.0));
        draw_line(0.0,floor,sw,floor,3.0*s,VIOLET);
        for orb in &orbs {
            if !orb.taken {
                let ox=orb.x-camera;
                if ox>-30.0 && ox<sw+30.0 {
                    let c=if model==Model::Dalton || model==Model::Rutherford {ORANGE} else {VIOLET};
                    draw_circle(ox,orb.y,9.0*s,Color::new(c.r,c.g,c.b,0.22));
                    draw_circle(ox,orb.y,4.5*s,c);
                }
            }
        }
        let px=x-camera;
        draw_circle(px,y,23.0*s,Color::new(0.51,0.50,1.0,0.20));
        draw_circle(px,y,13.0*s,ORANGE);
        draw_circle(px+4.0*s,y-4.0*s,4.0*s,WHITE);
        if pulse>0.0 { draw_circle_lines(px,y,(55.0+(0.22-pulse)*250.0)*s,3.0*s,ORANGE); }

        draw_rectangle(18.0*s,16.0*s,sw-36.0*s,54.0*s,Color::new(0.015,0.035,0.085,0.90));
        draw_text("SIGNAL//NULL",34.0*s,49.0*s,25.0*s,ORANGE);
        draw_text(model.label(),sw*0.39,47.0*s,19.0*s,VIOLET);
        draw_text(&format!("SCORE {:06}",score),sw-220.0*s,47.0*s,18.0*s,WHITE);
        draw_text("CORE",34.0*s,sh-43.0*s,13.0*s,VIOLET);
        draw_rectangle(90.0*s,sh-55.0*s,180.0*s,12.0*s,Color::new(0.18,0.20,0.32,1.0));
        draw_rectangle(90.0*s,sh-55.0*s,180.0*s*energy/100.0,12.0*s,ORANGE);
        draw_text("A/D MOVE  SPACE JUMP  TAB SHIFT  Z PULSE",sw-430.0*s,sh-38.0*s,13.0*s,
            Color::new(0.72,0.75,0.88,1.0));
        draw_circle(72.0*s,sh-115.0*s,38.0*s,Color::new(0.51,0.50,1.0,0.12));
        draw_circle_lines(72.0*s,sh-115.0*s,38.0*s,2.0*s,VIOLET);
        draw_circle(sw-78.0*s,sh-115.0*s,34.0*s,Color::new(0.98,0.36,0.10,0.20));
        draw_circle_lines(sw-78.0*s,sh-115.0*s,34.0*s,2.0*s,ORANGE);
        draw_text("JUMP",sw-100.0*s,sh-108.0*s,13.0*s,WHITE);
        draw_text("SHIFT: TAP TOP-RIGHT",sw-250.0*s,91.0*s,12.0*s,VIOLET);
        next_frame().await;
    }
}
