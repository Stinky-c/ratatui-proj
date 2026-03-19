use crate::components::{Initializable, StatefulWidgetState};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::prelude::{StatefulWidget, Widget};

pub(crate) struct MainComponent;

impl Initializable for MainComponent {
    fn init() -> (Box<Self>, Box<<Self as StatefulWidget>::State>) {
        let self_ = Self {};
        (Box::new(self_), Box::new(MainComponentState::default()))
    }
}

impl StatefulWidget for MainComponent {
    type State = MainComponentState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        todo!()
    }
}

#[derive(Debug, Default)]
pub(crate) struct MainComponentState {}

impl StatefulWidgetState for MainComponentState {}
