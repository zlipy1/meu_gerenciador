use eframe::egui;
use std::collections::HashMap;
use sysinfo::System;

enum Status{
    Alerta,
    Pesado,
    Leve,
}


fn avaliar(mb: u64) -> Status {
    if mb > 1000 {
        Status::Alerta
    } else if mb > 500 {
        Status::Pesado
    } else {
        Status::Leve
    }
}

fn limpar_nome(nome_bruto: &str) -> String {
    nome_bruto
        .replace(".exe", "")
        .replace(".Root", "")
}

struct GrupoProcesso {
    nome: String,
    ram_total_mb: u64,
    pids: Vec<sysinfo::Pid>,
}

struct MeuApp {
    sys: System,
    grupos: Vec<GrupoProcesso>,
}

impl MeuApp {
    fn new() -> Self {
        let sys = System::new_all().expect("Erro ao iniciar o monitor");
        let mut app = Self {
            sys,
            grupos: Vec::new(),
        };
        app.atualizar_lista();
        app
    }


    fn atualizar_lista(&mut self) {
        self.sys.refresh_all();

        let mut mapa: HashMap<String, (u64, Vec<sysinfo::Pid>)> = HashMap::new();

        for (pid, processo) in self.sys.processes() {
            let nome = limpar_nome(&processo.name().to_string_lossy());
            let ram_mb = processo.memory() / 1024 / 1024;

            let entrada = mapa.entry(nome).or_insert((0, Vec::new()));
            entrada.0 += ram_mb;
            entrada.1.push(*pid);
        }
        
        self.grupos.clear();
        for (nome, (ram_total_mb, pids)) in mapa {
            if ram_total_mb > 100 {
                self.grupos.push(GrupoProcesso{
                    nome,
                    ram_total_mb,
                    pids,
                });
            }
        }

        self.grupos.sort_by(|a, b| b.ram_total_mb.cmp(&a.ram_total_mb));
    }

    fn finalizar_grupo(&mut self, pids: &[sysinfo::Pid]) {
        let processos = self.sys.processes();
        for pid in pids {
            if let Some(processo) = processos.get(pid) {
                processo.kill();
            }
        }
    self.atualizar_lista();
    }
}



impl eframe::App for MeuApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Gerenciador de Tarefas (Rust)");

            if ui.button("Atualizar Lista").clicked() {
                self.atualizar_lista();
            }

            ui.separator();

            let mut pids_para_finalizar: Option<Vec<sysinfo::Pid>> = None;

            egui::ScrollArea::vertical().show(ui, |ui| {
                for grupo in &self.grupos {
                    let (texto_status, cor) = match avaliar(grupo.ram_total_mb) {
                        Status::Alerta => ("ALERTA", egui::Color32::from_rgb(255, 90, 90)),
                        Status::Pesado => ("PESADO", egui::Color32::from_rgb(255, 180, 70)),
                        Status::Leve => ("LEVE", egui::Color32::from_rgb(100, 220, 120)),
                    };

                    ui.horizontal(|ui| {
                        ui.colored_label(cor, format!("[{}]", texto_status));
                        ui.label(format!(
                            "{} ({}) -> {} MB",
                            grupo.nome,
                            grupo.pids.len(),
                            grupo.ram_total_mb
                        ));
                        if ui.button("Finalizar Tarefa").clicked() {
                            pids_para_finalizar = Some(grupo.pids.clone());
                        }
                    });
                }
            });
            if let Some(pids) = pids_para_finalizar {
                self.finalizar_grupo(&pids);
            }
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Gerenciador de Tarefas",
        options,
        Box::new(|_cc| Ok(Box::new(MeuApp::new()))),
    )
}