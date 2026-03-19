mod main;

pub(crate) use main::MainComponent;
use ratatui::prelude::StatefulWidget;
use std::collections::HashMap;

pub(crate) type StatefulWidgetMap<K> = HashMap<K, (BoxedStatefulWidget, BoxedStatefulWidgetState)>;

type BoxedStatefulWidget = Box<dyn StatefulWidget<State = dyn StatefulWidgetState>>;
type BoxedStatefulWidgetState = Box<dyn StatefulWidgetState>;

pub(crate) trait Initializable: StatefulWidget {
    fn init() -> (Box<Self>, Box<Self::State>);
}

pub(crate) trait StatefulWidgetState {
    // fn new() -> Self;
}
