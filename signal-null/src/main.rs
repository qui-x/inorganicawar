use macroquad::prelude::*;

const NAVY: Color = Color::new(0.004, 0.043, 0.129, 1.0);
const VIOLET: Color = Color::new(0.514, 0.506, 1.0, 1.0);
const ORANGE: Color = Color::new(0.992, 0.584, 0.314, 1.0);
const CYAN: Color = Color::new(0.18, 0.84, 0.91, 1.0);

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
    fn ability(self) -> &'static str {
        match self {
            Self::Dalton => "MASSA: rompe estruturas",
            Self::Thomson => "CARGA: atrai fragmentos",
            Self::Rutherford => "NUCLEO: impulso frontal",
            Self::Bohr => "NIVEIS: escudo de energia",
            Self::Quantum => "FASE: atravessa materia",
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
    fn color(self) -> Color {
        match self {
            Self::Dalton => ORANGE,
            Self::Thomson => CYAN,
            Self::Rutherford => Color::new(1.0, 0.35, 0.34, 1.0),
            Self::Bohr => VIOLET,
            Self::Quantum => Color::new(0.73, 0.62, 1.0, 1.0),
        }
    }
}

struct Orb { x: f32, y: f32, taken: bool }
struct Barrier { x: f32, height: f32, broken: bool }

fn window_conf() -> Conf {
    Conf {
        window_title: "SIGNAL//NULL — Atomic Evolution".to_owned(),
        window_width: 1280,
        window_height: 720,
        fullscreen: true,
        ..Default::default()
    }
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
    let mut ability_time = 0.0f32;
    let mut cooldown = 0.0f32;
    let mut hurt_flash = 0.0f32;
    let mut message_time = 5.0f32;
    let mut message = "PROTOCOLO 01 // COLETE FRAGMENTOS DE SINAL".to_owned();

    let mut orbs = (0..42).map(|i| Orb {
        x: 520.0 + i as f32 * 245.0,
        y: 390.0 - ((i * 37) % 150) as f32,
        taken: false,
    }).collect::<Vec<_>>();
    let mut barriers = (0..14).map(|i| Barrier {
        x: 1050.0 + i as f32 * 720.0,
        height: 58.0 + ((i * 29) % 65) as f32,
        broken: false,
    }).collect::<Vec<_>>();

    loop {
        let dt = get_frame_time().min(0.033);
        let sw = screen_width();
        let sh = screen_height();
        let s = sh / 720.0;
        let floor = sh - 105.0 * s;
        let player_radius = 19.0 * s;

        if is_key_pressed(KeyCode::Escape) { break; }
        if (is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Up)) && grounded {
            vy = -620.0 * s;
            grounded = false;
        }
        if is_key_pressed(KeyCode::Tab) {
            model = model.next();
            message = format!("MODELO ATIVO // {}", model.label());
            message_time = 2.2;
        }

        let mut axis = 0.0;
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) { axis -= 1.0; }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) { axis += 1.0; }

        let mut jump_pressed = false;
        let mut ability_pressed = is_key_pressed(KeyCode::Z) || is_key_pressed(KeyCode::X);
        for touch in touches() {
            let p = touch.position;
            if touch.phase == TouchPhase::Started {
                if p.y < sh * 0.25 && p.x > sw * 0.76 {
                    model = model.next();
                    message = format!("MODELO ATIVO // {}", model.label());
                    message_time = 2.2;
                } else if p.x > sw * 0.70 && p.y > sh * 0.67 {
                    jump_pressed = true;
                } else if p.x < sw * 0.50 && p.y > sh * 0.60 {
                    jump_pressed = true;
                } else if p.x > sw * 0.50 {
                    ability_pressed = true;
                }
            }
            if p.x < sw * 0.48 && p.y > sh * 0.58 {
                axis = if p.x < sw * 0.23 { -1.0 } else { 1.0 };
            }
        }
        if jump_pressed && grounded {
            vy = -620.0 * s;
            grounded = false;
        }

        cooldown = (cooldown - dt).max(0.0);
        ability_time = (ability_time - dt).max(0.0);
        hurt_flash = (hurt_flash - dt).max(0.0);
        message_time = (message_time - dt).max(0.0);

        if ability_pressed && cooldown <= 0.0 && energy >= 12.0 {
            energy -= 12.0;
            cooldown = 1.05;
            ability_time = match model {
                Model::Dalton => 0.30,
                Model::Thomson => 1.65,
                Model::Rutherford => 0.42,
                Model::Bohr => 1.55,
                Model::Quantum => 1.25,
            };
            match model {
                Model::Dalton => {
                    for b in &mut barriers {
                        if !b.broken && (b.x - x).abs() < 175.0 * s {
                            b.broken = true;
                            score += 150;
                        }
                    }
                    message = "IMPACTO // ESTRUTURA DESINTEGRADA".to_owned();
                }
                Model::Thomson => message = "CAMPO ELETRICO // ATRAÇÃO ATIVA".to_owned(),
                Model::Rutherford => {
                    x += 185.0 * s;
                    message = "DISPERSAO // IMPULSO DO NUCLEO".to_owned();
                }
                Model::Bohr => message = "NIVEIS QUANTIZADOS // ESCUDO ATIVO".to_owned(),
                Model::Quantum => message = "SUPERPOSICAO // FASE ATIVA".to_owned(),
            }
            message_time = 1.8;
        }

        let speed = if model == Model::Rutherford && ability_time > 0.0 {
            560.0
        } else { 330.0 };
        x = (x + axis * speed * s * dt).max(35.0 * s);
        vy += 1550.0 * s * dt;
        y += vy * dt;
        if y >= floor - player_radius * 2.0 {
            y = floor - player_radius * 2.0;
            vy = 0.0;
            grounded = true;
        }
        camera = (x - sw * 0.30).max(0.0);

        // O campo de Thomson aproxima fragmentos; os demais modelos os coletam por contato.
        for orb in &mut orbs {
            if orb.taken { continue; }
            if model == Model::Thomson && ability_time > 0.0 {
                let dx = x - orb.x;
                let dy = y - orb.y;
                let distance = (dx * dx + dy * dy).sqrt();
                if distance < 260.0 * s {
                    orb.x += dx * dt * 2.8;
                    orb.y += dy * dt * 2.8;
                }
            }
            if (orb.x - x).abs() < 39.0 * s && (orb.y - y).abs() < 48.0 * s {
                orb.taken = true;
                score += 100;
                energy = (energy + 9.0).min(100.0);
                message = "FRAGMENTO RECUPERADO // +100".to_owned();
                message_time = 0.8;
            }
        }

        // Barreiras exigem Dalton, ou atravessamento temporário do modelo quântico.
        for barrier in &mut barriers {
            if barrier.broken { continue; }
            let bx = barrier.x - camera;
            let px = x - camera;
            let top = floor - barrier.height * s;
            let overlaps = (px + player_radius > bx) && (px - player_radius < bx + 30.0 * s)
                && (y + player_radius > top);
            if overlaps {
                if model == Model::Quantum && ability_time > 0.0 {
                    // A fase permite atravessar a estrutura sem colisão.
                } else if model == Model::Bohr && ability_time > 0.0 {
                    barrier.broken = true;
                    score += 50;
                } else if model == Model::Rutherford && ability_time > 0.0 {
                    barrier.broken = true;
                    score += 100;
                } else {
                    energy = (energy - 18.0).max(0.0);
                    hurt_flash = 0.22;
                    x = (barrier.x - 55.0 * s).max(35.0 * s);
                    vy = -180.0 * s;
                    barrier.broken = true;
                    message = "COLISAO // BARREIRA ROMPIDA COM CUSTO".to_owned();
                    message_time = 1.3;
                }
            }
        }

        energy = (energy - dt * 0.75).max(0.0);
        if energy <= 0.0 {
            message = "ENERGIA CRITICA // RECUPERE FRAGMENTOS".to_owned();
            message_time = 1.0;
        }

        clear_background(NAVY);
        for i in 0..22 {
            let gx = (i as f32 * 100.0 - (camera * 0.22) % 100.0) * s;
            draw_line(gx, 0.0, gx, sh, 1.0, Color::new(0.20, 0.24, 0.42, 0.20));
        }
        for i in 0..8 {
            let gy = i as f32 * sh / 8.0;
            draw_line(0.0, gy, sw, gy, 1.0, Color::new(0.20, 0.24, 0.42, 0.18));
        }

        // Visualização didática: modelos históricos são representações, não transformações reais do átomo.
        let cx = sw * 0.78;
        let cy = sh * 0.39;
        let mc = model.color();
        draw_circle(cx, cy, 23.0 * s, Color::new(0.98, 0.36, 0.10, 0.24));
        draw_circle_lines(cx, cy, 23.0 * s, 2.0 * s, ORANGE);
        match model {
            Model::Dalton => {
                draw_circle(cx, cy, 48.0 * s, Color::new(0.99, 0.58, 0.31, 0.08));
            }
            Model::Thomson => {
                draw_circle(cx, cy, 58.0 * s, Color::new(0.18, 0.84, 0.91, 0.12));
                for i in 0..8 {
                    let a = i as f32 * std::f32::consts::TAU / 8.0;
                    draw_circle(cx + a.cos() * 48.0 * s, cy + a.sin() * 32.0 * s, 4.0 * s, CYAN);
                }
            }
            Model::Rutherford | Model::Bohr => {
                let count = if model == Model::Bohr { 3 } else { 2 };
                for i in 0..count {
                    let angle = i as f32 * 0.85;
                    draw_ellipse_lines(cx, cy, (78.0 + i as f32 * 20.0) * s,
                        (32.0 + i as f32 * 8.0) * s, angle, 1.4 * s, mc);
                }
            }
            Model::Quantum => {
                for i in 0..70 {
                    let a = i as f32 * 2.399;
                    let r = (18 + ((i * 17) % 91)) as f32 * s;
                    draw_circle(cx + a.cos() * r, cy + a.sin() * r * 0.62,
                        2.0 * s, Color::new(0.73, 0.62, 1.0, 0.24));
                }
                draw_ellipse_lines(cx, cy, 112.0 * s, 72.0 * s, 0.0, 1.0 * s,
                    Color::new(0.73, 0.62, 1.0, 0.45));
            }
        }

        draw_rectangle(0.0, floor, sw, sh - floor, Color::new(0.035, 0.075, 0.15, 1.0));
        draw_line(0.0, floor, sw, floor, 3.0 * s, VIOLET);

        for barrier in &barriers {
            if barrier.broken { continue; }
            let bx = barrier.x - camera;
            if bx > -45.0 && bx < sw + 45.0 {
                let h = barrier.height * s;
                draw_rectangle(bx, floor - h, 30.0 * s, h, Color::new(0.34, 0.18, 0.31, 0.92));
                draw_rectangle_lines(bx, floor - h, 30.0 * s, h, 2.0 * s, ORANGE);
                draw_line(bx + 5.0 * s, floor - h + 8.0 * s, bx + 25.0 * s,
                    floor - 8.0 * s, 1.0 * s, Color::new(1.0, 0.58, 0.31, 0.65));
            }
        }

        for orb in &orbs {
            if !orb.taken {
                let ox = orb.x - camera;
                if ox > -30.0 && ox < sw + 30.0 {
                    draw_circle(ox, orb.y, 10.0 * s, Color::new(mc.r, mc.g, mc.b, 0.20));
                    draw_circle(ox, orb.y, 4.5 * s, mc);
                }
            }
        }

        let px = x - camera;
        let player_color = if hurt_flash > 0.0 { WHITE } else { ORANGE };
        draw_circle(px, y, 25.0 * s, Color::new(mc.r, mc.g, mc.b, 0.20));
        draw_circle(px, y, 14.0 * s, player_color);
        draw_circle(px + 4.0 * s, y - 4.0 * s, 4.0 * s, WHITE);
        if ability_time > 0.0 {
            let radius = match model {
                Model::Dalton => 65.0,
                Model::Thomson => 90.0,
                Model::Rutherford => 54.0,
                Model::Bohr => 43.0,
                Model::Quantum => 72.0,
            };
            draw_circle_lines(px, y, radius * s, 2.5 * s, mc);
            if model == Model::Quantum {
                draw_circle(px, y, 30.0 * s, Color::new(0.73, 0.62, 1.0, 0.18));
            }
        }

        // HUD
        draw_rectangle(16.0 * s, 14.0 * s, sw - 32.0 * s, 66.0 * s,
            Color::new(0.015, 0.035, 0.085, 0.94));
        draw_text("SIGNAL//NULL", 32.0 * s, 43.0 * s, 23.0 * s, ORANGE);
        draw_text(model.label(), sw * 0.37, 42.0 * s, 18.0 * s, mc);
        draw_text(&format!("SCORE {:06}", score), sw - 205.0 * s, 42.0 * s, 17.0 * s, WHITE);
        draw_text(model.ability(), 32.0 * s, 66.0 * s, 12.0 * s, Color::new(0.72, 0.78, 0.91, 1.0));

        draw_text("ENERGIA", 30.0 * s, sh - 38.0 * s, 12.0 * s, VIOLET);
        draw_rectangle(100.0 * s, sh - 49.0 * s, 170.0 * s, 10.0 * s,
            Color::new(0.18, 0.20, 0.32, 1.0));
        draw_rectangle(100.0 * s, sh - 49.0 * s, 170.0 * s * energy / 100.0, 10.0 * s, mc);
        draw_text("A/D MOVER  ESPACO SALTAR  TAB MODELO  Z/X HABILIDADE",
            sw - 470.0 * s, sh - 30.0 * s, 11.0 * s, Color::new(0.72, 0.75, 0.88, 1.0));

        if message_time > 0.0 {
            let w = measure_text(&message, None, 15, 1.0).width;
            draw_rectangle((sw - w) * 0.5 - 18.0 * s, 96.0 * s, w + 36.0 * s, 30.0 * s,
                Color::new(0.015, 0.035, 0.085, 0.86));
            draw_text(&message, (sw - w) * 0.5, 117.0 * s, 15.0 * s, mc);
        }

        // Controles touch visíveis: esquerda/direita, salto e habilidade.
        draw_circle(66.0 * s, sh - 112.0 * s, 34.0 * s, Color::new(0.51, 0.50, 1.0, 0.10));
        draw_circle_lines(66.0 * s, sh - 112.0 * s, 34.0 * s, 2.0 * s, VIOLET);
        draw_text("MOVE", 42.0 * s, sh - 108.0 * s, 11.0 * s, WHITE);
        draw_circle(sw - 132.0 * s, sh - 112.0 * s, 31.0 * s, Color::new(0.18, 0.84, 0.91, 0.12));
        draw_circle_lines(sw - 132.0 * s, sh - 112.0 * s, 31.0 * s, 2.0 * s, CYAN);
        draw_text("PODER", sw - 154.0 * s, sh - 108.0 * s, 10.0 * s, WHITE);
        draw_circle(sw - 55.0 * s, sh - 112.0 * s, 31.0 * s, Color::new(0.98, 0.36, 0.10, 0.18));
        draw_circle_lines(sw - 55.0 * s, sh - 112.0 * s, 31.0 * s, 2.0 * s, ORANGE);
        draw_text("PULO", sw - 75.0 * s, sh - 108.0 * s, 10.0 * s, WHITE);

        next_frame().await;
    }
}
