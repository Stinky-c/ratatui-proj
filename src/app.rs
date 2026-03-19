use crate::components;
use crate::components::{Initializable, MainComponent, StatefulWidgetMap, StatefulWidgetState};
use color_eyre::Result;
use ratatui::prelude::StatefulWidget;
use std::collections::HashMap;

#[derive(Eq, Hash, PartialEq, Clone, Debug, Copy)]
enum SelectedTab {
    Main,
}

#[derive(Debug, Default, PartialEq, Eq)]
enum RunningState {
    #[default]
    Run,
    Shutdown,
}

pub(crate) struct App {
    running_state: RunningState,
    selected_tab: SelectedTab,
    components: StatefulWidgetMap<SelectedTab>,
}

impl App {
    pub(crate) fn new() -> Self {
        let mut components: StatefulWidgetMap<SelectedTab> = HashMap::new();
        let main_component = MainComponent::init();
        components.insert(SelectedTab::Main, main_component);
        Self {
            running_state: RunningState::Run,
            selected_tab: SelectedTab::Main,
            components,
        }
    }
    pub(crate) fn run(&mut self) -> Result<()> {
        let mut term = ratatui::init();
        loop {
            let comp = self.components.get(&self.selected_tab);
            term.draw(|frame| {})?;
        }
        ratatui::restore();
        Ok(())
    }
}
