use eframe::egui;
use egui_commonmark::*;
use ollama_rs::{Ollama, generation::completion::request::GenerationRequest};
 fn main() -> eframe::Result {
    env_logger::init();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([320.0,240.0]),
        ..Default::default()
    };
    //i need to run it as as
    eframe::run_native("Ollama GUI Client", 
    options,
    Box::new(|cc|
    {
        egui_extras::install_image_loaders(&cc.egui_ctx);

        Ok(Box::<MyApp>::default())
    }),
)
}

struct MyApp {
    input: String,
    model_output: String,
}
impl Default for MyApp {
    fn default() -> Self {
        Self {
            input: "".to_owned(),
            model_output: "".to_owned(),
        }
    }
}
impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Ollama GUI Client");
            let mut cache = CommonMarkCache::default();
            CommonMarkViewer::new().show(ui, &mut cache, &self.model_output);
            ui.horizontal(|ui| {
                let input_label = ui.label("Please input your prompt: ");
                ui.text_edit_singleline(&mut self.input)
                    .labelled_by(input_label.id);
                 if ui.button("Enter").clicked() {
                        run_ollama(&mut self.input, &mut self.model_output);
                    
            }
            });
        });
    }
}

 fn run_ollama(prompt: &mut String, output: &mut String) {
    let ollama = Ollama::default();
    // let model = "granite-code:8b".to_string();
    let model = "llama2-uncensored:7b".to_string();
    let new_prompt = prompt.to_string();
    // let mut res_future = async {ollama.generate(GenerationRequest::new(model, new_prompt)).await};
    let rs_future = tokio::runtime::Runtime::new().unwrap();
    let res = rs_future.block_on(async {ollama.generate(GenerationRequest::new(model, new_prompt)).await});

    if let Ok(res) = res {
        *output = res.response;
        println!();
    }
}
//gotta switch the ollama prompter to async, causing whole app to freeze up =