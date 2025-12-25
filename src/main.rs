use eframe::egui;
use rand::prelude::IndexedRandom;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "Tic Tac Toe",
        options,
        Box::new(|_cc| Box::new(TicTacToeApp::default())),
    )
}

struct TicTacToeApp {
    board: [char; 9],
    game_over: bool,
    message: String,
}

/*
|--------------------------------------------------------------------------
| Default
|--------------------------------------------------------------------------
| char default = '\0' ❌
| Biz boş hücreyi ' ' kullanıyoruz ✅
*/
impl Default for TicTacToeApp {
    fn default() -> Self {
        Self {
            board: [' '; 9],
            game_over: false,
            message: String::new(),
        }
    }
}

impl eframe::App for TicTacToeApp {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🎮 Tic Tac Toe");
            ui.add_space(12.0);

            egui::Grid::new("board")
                .spacing([10.0, 10.0])
                .show(ui, |ui| {
                    for i in 0..9 {
                        let symbol = match self.board[i] {
                            'X' => egui::RichText::new("X")
                                .size(40.0)
                                .color(egui::Color32::LIGHT_BLUE),
                            'O' => egui::RichText::new("O")
                                .size(40.0)
                                .color(egui::Color32::LIGHT_RED),
                            _ => egui::RichText::new(" ").size(40.0),
                        };

                        if ui
                            .add_sized([80.0, 80.0], egui::Button::new(symbol))
                            .clicked()
                            && !self.game_over
                            && self.board[i] == ' '
                        {
                            self.board[i] = 'X';
                            self.check_state();

                            if !self.game_over {
                                self.computer_move();
                                self.check_state();
                            }
                        }

                        if i % 3 == 2 {
                            ui.end_row();
                        }
                    }
                });

            ui.add_space(15.0);

            if !self.message.is_empty() {
                ui.label(
                    egui::RichText::new(&self.message)
                        .size(18.0)
                        .strong(),
                );
            }

            ui.add_space(10.0);

            if ui.button("🔄 Yeniden Başla").clicked() {
                *self = Self::default();
            }
        });
    }
}

impl TicTacToeApp {
    fn computer_move(&mut self) {
        // rand 0.9+ → thread_rng yerine rng()
        let mut rng = rand::rng();

        let empty: Vec<usize> = self
            .board
            .iter()
            .enumerate()
            .filter(|(_, c)| **c == ' ')
            .map(|(i, _)| i)
            .collect();

        if let Some(&i) = empty.choose(&mut rng) {
            self.board[i] = 'O';
        }
    }

    fn check_state(&mut self) {
        let wins = [
            [0, 1, 2],
            [3, 4, 5],
            [6, 7, 8],
            [0, 3, 6],
            [1, 4, 7],
            [2, 5, 8],
            [0, 4, 8],
            [2, 4, 6],
        ];

        for w in wins {
            if self.board[w[0]] != ' '
                && self.board[w[0]] == self.board[w[1]]
                && self.board[w[1]] == self.board[w[2]]
            {
                self.game_over = true;
                self.message = format!("🎉 {} kazandı!", self.board[w[0]]);
                return;
            }
        }

        if !self.board.contains(&' ') {
            self.game_over = true;
            self.message = "🤝 Berabere!".to_string();
        }
    }
}

