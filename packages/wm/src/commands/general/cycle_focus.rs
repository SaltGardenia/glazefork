use anyhow::Context;
use wm_common::WindowState;

use crate::{
  commands::container::set_focused_descendant,
  traits::{CommonGetters, WindowGetters},
  user_config::UserConfig,
  wm_state::WmState,
};

/// Cycles focus through windows of different states. In order, this will
/// change from tiling -> floating -> fullscreen -> minimized, then back to
/// tiling.
///
/// Does nothing if a workspace is focused.
#[allow(clippy::fn_params_excessive_bools)]
pub fn cycle_focus(
  omit_floating: bool,
  omit_fullscreen: bool,
  omit_minimized: bool,
  omit_tiling: bool,
  state: &mut WmState,
  config: &UserConfig,
) -> anyhow::Result<()> {
  let focused_container =
    state.focused_container().context("No focused container.")?;

  if let Ok(window) = focused_container.as_window_container() {
    let workspace = window.workspace().context("No workspace.")?;

    let current = window.state();
    let mut next = next_state(&current, config);

    loop {
      // Break if we have cycled back to the current state.
      if current.is_same_state(&next) {
        break;
      }

      // Skip the next state if it is to be omitted.
      if (omit_floating && matches!(next, WindowState::Floating(_)))
        || omit_fullscreen && matches!(next, WindowState::Fullscreen(_))
        || omit_minimized && matches!(next, WindowState::Minimized)
        || omit_tiling && matches!(next, WindowState::Tiling)
      {
        next = next_state(&next, config);
        continue;
      }

      // Get window that matches the next state.
      let window_of_type = workspace
        .descendant_focus_order()
        .filter_map(|descendant| descendant.as_window_container().ok())
        .find(|descendant| {
          matches!(
            (descendant.state(), &next),
            (WindowState::Floating(_), WindowState::Floating(_))
              | (WindowState::Fullscreen(_), WindowState::Fullscreen(_))
              | (WindowState::Minimized, WindowState::Minimized)
              | (WindowState::Tiling, WindowState::Tiling)
          )
        });

      if let Some(window) = window_of_type {
        set_focused_descendant(&window.into(), None);
        state.pending_sync.queue_focus_change().queue_cursor_jump();
        break;
      }

      next = next_state(&next, config);
    }
  }

  Ok(())
}

fn next_state(
  current_state: &WindowState,
  config: &UserConfig,
) -> WindowState {
  match current_state {
    WindowState::Floating(_) => WindowState::Fullscreen(
      config
        .value
        .window_behavior
        .state_defaults
        .fullscreen
        .clone(),
    ),
    WindowState::Fullscreen(_) => WindowState::Minimized,
    WindowState::Minimized => WindowState::Tiling,
    WindowState::Tiling => WindowState::Floating(
      config.value.window_behavior.state_defaults.floating.clone(),
    ),
  }
}

#[cfg(test)]
mod tests {
  use tokio::sync::mpsc;
  use uuid::Uuid;
  use wm_common::{
    FloatingStateConfig, FullscreenStateConfig, WindowState,
  };
  use wm_platform::Dispatcher;

  use super::cycle_focus;
  use crate::{
    commands::container::{attach_container, set_focused_descendant},
    models::{Container, Monitor, TilingWindow, Workspace},
    traits::CommonGetters,
    user_config::UserConfig,
    wm_state::WmState,
  };

  struct Fixture {
    state: WmState,
    config: UserConfig,
    tiling: Container,
    floating: Container,
    fullscreen: Container,
    minimized: Container,
  }

  impl Fixture {
    fn new(
      include_floating: bool,
      include_fullscreen: bool,
      include_minimized: bool,
    ) -> Self {
      let (event_tx, _event_rx) = mpsc::unbounded_channel();
      let (exit_tx, _exit_rx) = mpsc::unbounded_channel();
      let mut state = WmState::new(Dispatcher::mock(), event_tx, exit_tx);
      state.mark_initialized_for_test();

      let config = UserConfig::from_parsed_for_test(
        wm_common::ParsedConfig::default(),
      );
      let tiling_window = TilingWindow::mock().call();
      let floating_window = TilingWindow::mock().call().to_non_tiling(
        WindowState::Floating(FloatingStateConfig::default()),
        None,
      );
      let fullscreen_window = TilingWindow::mock().call().to_non_tiling(
        WindowState::Fullscreen(FullscreenStateConfig::default()),
        None,
      );
      let minimized_window = TilingWindow::mock()
        .call()
        .to_non_tiling(WindowState::Minimized, None);

      let tiling: Container = tiling_window.clone().into();
      let floating: Container = floating_window.clone().into();
      let fullscreen: Container = fullscreen_window.clone().into();
      let minimized: Container = minimized_window.clone().into();

      let mut non_tiling = Vec::new();
      if include_floating {
        non_tiling.push(floating_window);
      }
      if include_fullscreen {
        non_tiling.push(fullscreen_window);
      }
      if include_minimized {
        non_tiling.push(minimized_window);
      }

      let workspace_model = Workspace::mock()
        .name("1".to_string())
        .tiling_containers(vec![tiling_window.into()])
        .non_tiling_windows(non_tiling)
        .call();
      let monitor =
        Monitor::mock().workspaces(vec![workspace_model]).call();

      attach_container(
        &monitor.into(),
        &state.root_container.clone().into(),
        None,
      )
      .expect("attach monitor");

      Self {
        state,
        config,
        tiling,
        floating,
        fullscreen,
        minimized,
      }
    }

    fn focus(container: &Container) {
      set_focused_descendant(container, None);
    }

    #[allow(clippy::fn_params_excessive_bools)]
    fn cycle(
      &mut self,
      omit_floating: bool,
      omit_fullscreen: bool,
      omit_minimized: bool,
      omit_tiling: bool,
    ) {
      cycle_focus(
        omit_floating,
        omit_fullscreen,
        omit_minimized,
        omit_tiling,
        &mut self.state,
        &self.config,
      )
      .expect("cycle focus");
    }

    fn focused(&self) -> Uuid {
      self
        .state
        .focused_container()
        .expect("focused container")
        .id()
    }
  }

  #[test]
  fn cycles_through_window_states_in_order() {
    let mut fixture = Fixture::new(true, true, true);
    Fixture::focus(&fixture.tiling.clone());

    let expected = [
      fixture.floating.id(),
      fixture.fullscreen.id(),
      fixture.minimized.id(),
      fixture.tiling.id(),
    ];

    for id in expected {
      fixture.cycle(false, false, false, false);
      assert_eq!(fixture.focused(), id);
    }
  }

  #[test]
  fn skips_states_without_matching_windows() {
    let mut fixture = Fixture::new(false, false, true);
    Fixture::focus(&fixture.tiling.clone());

    fixture.cycle(false, false, false, false);
    assert_eq!(fixture.focused(), fixture.minimized.id());

    fixture.cycle(false, false, false, false);
    assert_eq!(fixture.focused(), fixture.tiling.id());
  }

  #[test]
  fn respects_each_omit_flag() {
    let mut fixture = Fixture::new(true, true, true);
    Fixture::focus(&fixture.tiling.clone());
    fixture.cycle(true, false, false, false);
    assert_eq!(fixture.focused(), fixture.fullscreen.id());

    let mut fixture = Fixture::new(true, true, true);
    Fixture::focus(&fixture.floating.clone());
    fixture.cycle(false, true, false, false);
    assert_eq!(fixture.focused(), fixture.minimized.id());

    let mut fixture = Fixture::new(true, true, true);
    Fixture::focus(&fixture.fullscreen.clone());
    fixture.cycle(false, false, true, false);
    assert_eq!(fixture.focused(), fixture.tiling.id());

    let mut fixture = Fixture::new(true, true, true);
    Fixture::focus(&fixture.minimized.clone());
    fixture.cycle(false, false, false, true);
    assert_eq!(fixture.focused(), fixture.floating.id());
  }

  #[test]
  fn all_other_states_omitted_keeps_current_focus() {
    let mut fixture = Fixture::new(true, true, true);
    Fixture::focus(&fixture.tiling.clone());

    fixture.cycle(true, true, true, false);
    assert_eq!(fixture.focused(), fixture.tiling.id());
  }

  #[test]
  fn workspace_focus_is_left_unchanged() {
    let (event_tx, _event_rx) = mpsc::unbounded_channel();
    let (exit_tx, _exit_rx) = mpsc::unbounded_channel();
    let mut state = WmState::new(Dispatcher::mock(), event_tx, exit_tx);
    state.mark_initialized_for_test();
    let config =
      UserConfig::from_parsed_for_test(wm_common::ParsedConfig::default());

    let workspace_model = Workspace::mock().name("1".to_string()).call();
    let workspace: Container = workspace_model.clone().into();
    let monitor = Monitor::mock().workspaces(vec![workspace_model]).call();
    attach_container(
      &monitor.into(),
      &state.root_container.clone().into(),
      None,
    )
    .expect("attach monitor");
    set_focused_descendant(&workspace, None);

    assert_eq!(
      state.focused_container().expect("focused container").id(),
      workspace.id()
    );

    cycle_focus(false, false, false, false, &mut state, &config)
      .expect("cycle focus");

    assert_eq!(
      state.focused_container().expect("focused container").id(),
      workspace.id()
    );
  }
}
