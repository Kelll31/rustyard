use super::*;
use iced::widget::column;
use packs::Status;

impl Rustyard {
    pub(super) fn selection_status(&self, app: Option<&App>) -> Status {
        app.filter(|a| a.manifest.kind == Kind::Application)
            .map_or(Status::Unavailable, |a| self.pack_status(a))
    }

    fn basket_entries(&self) -> impl Iterator<Item = (&str, Option<&App>, Status)> {
        self.basket.iter().map(|id| {
            let app = self.index.app(id);
            (id.as_str(), app, self.selection_status(app))
        })
    }

    pub(super) fn basket_ids(&self) -> Vec<String> {
        self.basket_entries()
            .filter(|(.., status)| *status == Status::Available)
            .map(|(id, ..)| id.to_owned())
            .collect()
    }

    pub(super) fn basket_action(&self, app: &App) -> Option<(&'static str, Message)> {
        let selected = self.basket.contains(app.id());
        if !selected && self.selection_status(Some(app)) != Status::Available {
            return None;
        }
        let t = self.t();
        let label = if selected { t.basket_remove() } else { t.basket_add() };
        Some((label, Message::SetBasket(app.id().to_owned(), !selected)))
    }

    pub(super) fn basket_button(&self, app: &App) -> Option<Element<'static, Message>> {
        let (label, action) = self.basket_action(app)?;
        let selected = self.basket.contains(app.id());
        let control = button(container(pixels::glyph(pixels::BASKET, 2.0)).center(30))
            .padding(0)
            .style(if selected { style::primary } else { style::secondary })
            .on_press(action);
        Some(hint(self.t(), control, label, tooltip::Position::Top))
    }

    pub(super) fn basket_view(&self) -> Element<'_, Message> {
        let t = self.t();
        if self.basket.is_empty() {
            return empty(
                t,
                t.basket_empty(),
                t.basket_intro(),
                Some((t.library_explore(), Message::Nav(Page::Discover))),
            );
        }
        let entries: Vec<_> = self.basket_entries().collect();
        let count = entries
            .iter()
            .filter(|(.., status)| *status == Status::Available)
            .count();
        let rows = entries
            .into_iter()
            .map(|(id, app, status)| {
                let name = app.map_or(id, |a| a.manifest.name.as_str());
                let status = match status {
                    Status::Available => None,
                    Status::Installed => Some(t.common_installed().to_owned()),
                    Status::Unavailable if app.is_none() => Some(t.apps_no_longer_in_registry().to_owned()),
                    Status::Unavailable => Some(self.busy_label(id).unwrap_or_else(|| t.pack_unavailable().to_owned())),
                };
                let details =
                    app.map(|_| small(t, t.common_details(), style::quiet).on_press(Message::Open(id.to_owned())));
                row![
                    self.framed(id, name, 36.0),
                    column![
                        text(name)
                            .font(t.semibold_font())
                            .size(15)
                            .wrapping(text::Wrapping::WordOrGlyph),
                        status.map(|s| muted(t, s).size(13)),
                    ]
                    .width(FILL)
                    .spacing(2),
                    details,
                    small(t, t.basket_remove(), style::secondary).on_press(Message::SetBasket(id.to_owned(), false)),
                ]
                .spacing(12)
                .align_y(Alignment::Center)
                .into()
            })
            .collect();
        column![
            heading(t, t.basket_title(), t.basket_intro()),
            row![
                small(t, t.pack_review(count), style::primary)
                    .on_press_maybe((count > 0).then_some(Message::ReviewBasket)),
                small(t, t.basket_clear(), style::quiet).on_press(Message::ClearBasket),
            ]
            .spacing(12),
            list(rows, [12, 8]),
        ]
        .spacing(18)
        .into()
    }
}
