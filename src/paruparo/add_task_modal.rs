use eframe::egui::{Align, Context, Id, Layout, Modal, Separator, TextEdit, vec2};

use crate::paruparo::{framed_button::FramedButton, framed_label::FramedLabel};

#[derive(Default)]
pub struct AddTaskModal {
	opened: bool,
	text: String,
}

impl AddTaskModal {
	pub fn open(&mut self) {
		self.opened = true;
	}
	pub fn show(&mut self, ctx: &Context) -> Option<String> {
		if !self.opened {
			return None;
		}
		let mut result = None;
		Modal::new(Id::unique("add_task_modal")).show(ctx, |ui| {
			ui.vertical_centered_justified(|ui| {
				FramedLabel::new("Add New Task").show(ui);
				ui.add(TextEdit::singleline(&mut self.text).hint_text("New task title"));
				ui.horizontal(|ui| {
					if FramedButton::new().center_text("Cancel").show(ui).clicked() {
						result = None;
						self.text.clear();
						self.opened = false;
					}
					ui.add(Separator::default().spacing(1.0));
					if FramedButton::new()
						.center_text("Confirm")
						.show(ui)
						.clicked() && !self.text.trim().is_empty()
					{
						result = Some(self.text.to_owned());
						self.text.clear();
						self.opened = false;
					}
				});
			});
		});
		result
	}
}
