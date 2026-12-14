use core::num;

use eframe::egui::{self, Key::P, Pos2, accesskit::Color};

use crate::{game::{Game, State, mancala::{Mancala, PitChoice::{self, *}, PlayerTurn::*}}, lib::minimax::{StoreDifference, minimax2}};

pub struct App {
    pub mancala: Mancala,

    pub move_at: Option<f64>

    // pub state: MancalaState,
}

impl App {
    pub fn new(mancala: Mancala) -> Self {
        // let state = mancala.default_state(); 
        Self { mancala, move_at: None }
    }

    
}

fn i_to_pit_index(i:u8) -> Option<u8>{
    match i {
        0 => Some(13),
        1 => Some(12),
        2 => Some(11),
        3 => Some(10),
        4 => Some(9),
        5 => Some(8),
        6 => Some(7),
        //7 => -1
        //8 => -1,
        9 => Some(0),
        10 => Some(1),
        11 => Some(2),
        12 => Some(3),
        13 => Some(4),
        14 => Some(5),
        15 => Some(6),
        _ => None
    }
}

const start_x: f32 = 50.0;
const start_y: f32 = 200.0;

const spacing_y: f32 = 100.0;
const spacing_x: f32 = 100.0;

const radius: f32 = 40.0;

const fibonachi_angle: f32 = 137.5;

fn pos_to_index( mouse_pos: Pos2) -> Option<u8> {
    let mut dist;
    for i in 0..16 {
        let circ_pos = egui::Pos2 { x: start_x + ((i%8) as f32 * spacing_x), y: start_y + ((i/8) as f32 * spacing_y) };
        dist = mouse_pos.distance(circ_pos);
        if (dist < radius) {
            return i_to_pit_index(i)
        }
    }

    None
}

fn pos_center (i:u8) -> egui::Pos2 {
    egui::Pos2 { x: start_x + ((i%8) as f32 * spacing_x), y: start_y + ((i/8) as f32 * spacing_y)  }
}

fn circle_offset (j:u8, num:u8) -> egui::Vec2 {
    egui::Vec2 { x: (radius/2.0) * (j as f32 * 360.0/num as f32).to_radians().sin(), y: (radius/2.0) *(j as f32* 360.0/num as f32).to_radians().cos()}
}

fn fibonachi_offset (j:u8) -> egui::Vec2 {
    let fib_rad_scale = 15.0;
    egui::Vec2 { x: (((j+1) as f32).sqrt() * fib_rad_scale) * ((j+1) as f32 * fibonachi_angle).to_radians().cos(), y: (((j+1) as f32).sqrt() * fib_rad_scale) *((j+1) as f32* fibonachi_angle).to_radians().sin()}
}


impl eframe::App for App {
    // let state = Mancala;

    

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {

        let now = ui.input(|i| i.time);

        
        match self.move_at {
            None => {
                // self.move_at = Some(now + 3.0);
                ();
            },
            Some(t) if now >= t => {
                println!("MOVE!");
                self.mancala.execute_make_move();
                self.move_at = None;
                // ();
            },
            Some(t) => {
                // println!("{}, Now:{}",t,now);
                ();
            }
        }
         

        //Loop
            //Take Player Whose Turn it is
            //Ask for Their Move
                //Match Player Type
                    // Human: Prompt Terminal
                    // AI: Run Expectimax
            //Apply move to board

        if ui.input(|i| i.key_pressed(egui::Key::Q)) { 
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }

        let painter = ui.painter();

        let idx = match self.mancala.state.playerturn { Player1 => 0, Player2 => 1 };
        let human_turn = self.mancala.players[idx].is_interactive();
         
        if(human_turn){
            //Apply move to board
            // self.mancala.make_move(self.mancala.players[0].choose_move(&self.mancala).unwrap_or(Pit0));

            if let Some(pos) = ui.input(|i| {
                if i.pointer.primary_clicked() { i.pointer.interact_pos() } else { None }
            }) {
                let pit = match pos_to_index(pos)
                    .and_then(|i| PitChoice::try_from(i as usize).ok()){
                        Some(v) => v,
                        None => {println!("Index error"); Pit1 } 
                        
                    };

                	if (self.mancala.state.is_valid_move(pit)){

                        self.mancala.state.make_move(pit);

                    } else {
                        println!("not a valid pit.");   
                    }
                  
                //There is probably some smarter way todo this. Defaulying to pit 1 doesnt make sense, and we want maybe some error emssage. Will come back to this if I feel liek it

                println!("{}", self.mancala.state);
                println!("({},{})",pos.x,pos.y);
            }

        } else {
            match self.move_at {
                None => {
                    self.mancala.schedule_make_move(self.mancala.players[idx].choose_move(&self.mancala.state).unwrap_or(Pit7));
                    // self.make_move( Pit1);
                    self.move_at = Some(now + 1.0);
                },
                Some(t) => {
                    ();
                }
            }
        }           

        if ui.input(|i| i.key_pressed(egui::Key::Enter)) { 
            println!("Enter");
            // self.mancala.make_move(&mut self.state, Pit1);
        }

        //Background (800,600) bounds
        let bg = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(800.0, 600.0));
        painter.rect_filled(bg, 0.0, egui::Color32::LIGHT_GRAY);


        //Turn Indicator
        let rectangle_turn;
        if(self.mancala.state.playerturn == Player1){
            rectangle_turn = egui::Rect::from_min_size(egui::pos2(start_x + spacing_x, start_y+spacing_y-radius), egui::vec2(((spacing_x) * 5.0), radius * 2.0));
            painter.rect_filled(rectangle_turn, 2, egui::Color32::GREEN ); 
        }else {
            rectangle_turn = egui::Rect::from_min_size(egui::pos2(start_x + spacing_x, start_y- radius), egui::vec2(((spacing_x) * 5.0), radius * 2.0));
            painter.rect_filled(rectangle_turn, 2, egui::Color32::RED ); 
        }
        

        

        let shading_shift: f32 = 2.0;

        let stone_radius: f32 = 10.0;

        let pocket_color = egui::Color32::BROWN;   
        let stone_color = egui::Color32::LIGHT_BLUE;     
        let stone_shade_color = egui::Color32::from_rgb(113,176,190);

        let stone_circle_radius: f32 = 10.0;


        //Pocket Cylander Joiners
        let rectangle = egui::Rect::from_min_size(egui::pos2(start_x - radius, start_y), egui::vec2(radius * 2.0, spacing_y));
        painter.rect_filled(rectangle, 0, pocket_color );

        let rectangle2 = egui::Rect::from_min_size(egui::pos2(start_x - radius + (7.0 * spacing_x), start_y), egui::vec2(radius * 2.0, spacing_y));
        painter.rect_filled(rectangle2, 0, pocket_color );
       
        for i in 0..16 {
        // for i in 0..2{
            //Top Row Circles
            painter.add(egui::Shape::ellipse_filled(egui::Pos2 { x: start_x + ((i%8) as f32 * spacing_x), y: start_y + ((i/8) as f32 * spacing_y) }, egui::Vec2 { x: radius, y: radius * (spacing_y/spacing_x)}, pocket_color));

            //Top Row Stones
            // painter.add(egui::Shape::ellipse_filled(egui::Pos2 { x: start_x + ((i%8) as f32 * spacing_x) + shading_shift, y: start_y + ((i/8) as f32 * spacing_y) + shading_shift  }, egui::Vec2 { x: stone_radius, y: stone_radius * (spacing_y/spacing_x)}, stone_shade_color));
            
            //;
            let mut pit_index;
            pit_index = i_to_pit_index(i);

            if let Some(_) = pit_index { 
                for j in 0..self.mancala.state.board[pit_index.unwrap() as usize] {
                    // painter.add(egui::Shape::ellipse_filled(pos_center(i) + egui::Vec2{x:0.0,y: (j as f32 * 10.0)}, egui::Vec2 { x: stone_radius, y: stone_radius * (spacing_y/spacing_x)}, stone_color));
                    painter.add(egui::Shape::ellipse_filled(pos_center(i) + circle_offset(j, self.mancala.state.board[pit_index.unwrap() as usize]), egui::Vec2 { x: stone_radius, y: stone_radius * (spacing_y/spacing_x)}, stone_color));
                    // painter.add(egui::Shape::ellipse_stroke(pos_center(i) + egui::Vec2{x:0.0,y: (j as f32 * 10.0)}, egui::Vec2 { x: stone_radius, y: stone_radius * (spacing_y/spacing_x)}, egui::Stroke::new(1.0, egui::Color32::DARK_GRAY)));
                    painter.add(egui::Shape::ellipse_stroke(pos_center(i) + circle_offset(j, self.mancala.state.board[pit_index.unwrap() as usize]), egui::Vec2 { x: stone_radius, y: stone_radius * (spacing_y/spacing_x)}, egui::Stroke::new(2.0, egui::Color32::DARK_GRAY)));
                } 
            }
        
        }
     
        //Eval Bar

        let eval_start_x:f32 = start_x + spacing_x;
        let eval_start_y:f32 = 400.0;
        let eval_bg_color = egui::Color32::GREEN;     

        // !!!TODO Only recalculate on Move
        // !!!TODO Not Need Mouse Drag.
        let pocket_diff = minimax2::<StoreDifference>(&self.mancala.state, Player1, 5);
        

        // let pocket_diff;
        // println!("{} EVAL")

        //0  ,-48 ,0
        //50 , 0  ,48
        //100, 48 ,96

        // let percent_score = 50.0;
        let percent_score:f32 = (pocket_diff + 48) as f32 * (100.0/96.0);

        let rectangle_e = egui::Rect::from_min_size(egui::pos2(eval_start_x, eval_start_y), egui::vec2(((spacing_x) * 5.0) * (percent_score/100.0), radius/2.0));
        painter.rect_filled(rectangle_e, 2, eval_bg_color );
        
        let rectangle_b = egui::Rect::from_min_size(egui::pos2(eval_start_x, eval_start_y), egui::vec2((spacing_x) * 5.0, radius/2.0));
        painter.rect_stroke(rectangle_b, 2, egui::Stroke::new(3.0, egui::Color32::DARK_GRAY), egui::StrokeKind::Outside );
        
        let rectangle_line = egui::Rect::from_min_size(egui::pos2(eval_start_x + (spacing_x * 2.5) - 2.5, eval_start_y), egui::vec2(5.0, radius/2.0));
        painter.rect_filled(rectangle_line, 2, egui::Color32::DARK_GRAY);

    }
}
