use slint::ComponentHandle;
use std::{cell::RefCell, collections::HashMap, rc::Rc};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum WindowKey {
    Properties(String),
    NewWizard(String),
    Find,
    Fsmo,
    Delegation(String),
    RaiseDfl,
    ResetPassword(String),
    Move(String),
    Rename(String),
    Delete(String),
    BulkDelete,
    ConnectDomain,
    ConnectDc,
    About,
    Custom(String),
}

pub struct ManagedWindow {
    show_fn: Box<dyn Fn()>,
    hide_fn: Box<dyn Fn()>,
    is_visible_fn: Box<dyn Fn() -> bool>,
    pub on_refresh: Option<Box<dyn Fn()>>,
}

impl ManagedWindow {
    pub fn new<W: ComponentHandle + 'static>(
        handle: &W,
        on_refresh: Option<Box<dyn Fn()>>,
    ) -> Self {
        let weak = handle.as_weak();
        Self {
            show_fn: Box::new({
                let weak = weak.clone();
                move || {
                    if let Some(h) = weak.upgrade() {
                        let _ = h.window().show();
                    }
                }
            }),
            hide_fn: Box::new({
                let weak = weak.clone();
                move || {
                    if let Some(h) = weak.upgrade() {
                        let _ = h.window().hide();
                    }
                }
            }),
            is_visible_fn: Box::new({
                let weak = weak.clone();
                move || weak.upgrade().is_some_and(|h| h.window().is_visible())
            }),
            on_refresh,
        }
    }

    pub fn from_callbacks(
        show: impl Fn() + 'static,
        hide: impl Fn() + 'static,
        is_visible: impl Fn() -> bool + 'static,
        on_refresh: Option<Box<dyn Fn()>>,
    ) -> Self {
        Self {
            show_fn: Box::new(show),
            hide_fn: Box::new(hide),
            is_visible_fn: Box::new(is_visible),
            on_refresh,
        }
    }

    pub fn show(&self) {
        (self.show_fn)();
    }

    pub fn hide(&self) {
        (self.hide_fn)();
    }

    pub fn is_visible(&self) -> bool {
        (self.is_visible_fn)()
    }
}

pub struct WindowManager {
    windows: HashMap<WindowKey, ManagedWindow>,
    refresh_listeners: Vec<Box<dyn Fn()>>,
}

pub type SharedWindowManager = Rc<RefCell<WindowManager>>;

impl WindowManager {
    pub fn new() -> Self {
        Self {
            windows: HashMap::new(),
            refresh_listeners: Vec::new(),
        }
    }

    pub fn new_shared() -> SharedWindowManager {
        Rc::new(RefCell::new(Self::new()))
    }

    pub fn is_open(&self, key: &WindowKey) -> bool {
        self.windows.get(key).is_some_and(|w| w.is_visible())
    }

    pub fn focus_or_show(&self, key: &WindowKey) -> bool {
        if let Some(managed) = self.windows.get(key) {
            if managed.is_visible() {
                managed.show();
                return true;
            }
        }
        false
    }

    pub fn register<W: ComponentHandle + 'static>(
        &mut self,
        key: WindowKey,
        handle: W,
        on_refresh: Option<Box<dyn Fn()>>,
    ) {
        // Keep the handle alive until Slint takes ownership of the visible component.
        self.register_managed(key, ManagedWindow::new(&handle, on_refresh));
    }

    pub fn register_managed(&mut self, key: WindowKey, managed: ManagedWindow) {
        managed.show();
        self.windows.insert(key, managed);
    }

    pub(crate) fn register_with_hide<W: ComponentHandle + 'static>(
        &mut self,
        key: WindowKey,
        handle: W,
        hide: impl Fn(&W) + 'static,
    ) {
        let weak = handle.as_weak();
        let mut managed = ManagedWindow::new(&handle, None);
        managed.hide_fn = Box::new(move || {
            if let Some(handle) = weak.upgrade() {
                hide(&handle);
            }
        });
        self.register_managed(key, managed);
    }

    pub fn close(&mut self, key: &WindowKey) {
        if let Some(managed) = self.windows.remove(key) {
            managed.hide();
        }
    }

    pub fn close_all(&mut self) {
        for (_, managed) in self.windows.drain() {
            managed.hide();
        }
    }

    pub fn on_refresh(&mut self, listener: impl Fn() + 'static) {
        self.refresh_listeners.push(Box::new(listener));
    }

    pub fn broadcast_refresh(&mut self) {
        self.windows.retain(|_, w| w.is_visible());
        for managed in self.windows.values() {
            if let Some(ref r) = managed.on_refresh {
                r();
            }
        }
        for listener in &self.refresh_listeners {
            listener();
        }
    }

    pub fn open_count(&self) -> usize {
        self.windows.values().filter(|w| w.is_visible()).count()
    }
}

impl Default for WindowManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_window_manager_lifecycle() {
        let mut wm = WindowManager::new();
        let key = WindowKey::Properties("test_user".into());
        assert!(!wm.is_open(&key));
        assert_eq!(wm.open_count(), 0);

        let refresh_count = Rc::new(RefCell::new(0));
        let count_clone = refresh_count.clone();
        wm.on_refresh(move || {
            *count_clone.borrow_mut() += 1;
        });

        let is_vis = Rc::new(RefCell::new(true));
        let is_vis_clone = is_vis.clone();
        let managed =
            ManagedWindow::from_callbacks(|| {}, || {}, move || *is_vis_clone.borrow(), None);
        wm.register_managed(key.clone(), managed);
        assert!(wm.is_open(&key));
        assert_eq!(wm.open_count(), 1);

        wm.broadcast_refresh();
        assert_eq!(*refresh_count.borrow(), 1);

        *is_vis.borrow_mut() = false;
        assert!(!wm.is_open(&key));
        wm.broadcast_refresh();
        assert_eq!(wm.open_count(), 0);
    }
}
