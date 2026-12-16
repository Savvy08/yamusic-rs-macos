// Иконка в верхней строке меню macOS (NSStatusBar): левый клик открывает карточку-плеер, правый - меню.

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{define_class, msg_send, sel, AnyThread, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSApplication, NSEventMask, NSEventType, NSImage, NSMenu, NSMenuItem, NSScreen, NSStatusBar,
    NSStatusItem,
};
use objc2_foundation::{NSData, NSObject, NSSize, NSString};
use std::cell::RefCell;

pub enum Action {
    // Логические экранные координаты (top-left) центра и нижней границы иконки в верхнем баре.
    TogglePopover(f64, f64),
    Show,
    Quit,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "YaMusicMenuTarget"]
    struct MenuTarget;

    impl MenuTarget {
        #[unsafe(method(onStatusClick:))]
        fn on_status_click(&self, _sender: Option<&AnyObject>) {
            handle_status_click();
        }

        #[unsafe(method(onShow:))]
        fn on_show(&self, _sender: Option<&AnyObject>) {
            fire(Action::Show);
        }

        #[unsafe(method(onQuit:))]
        fn on_quit(&self, _sender: Option<&AnyObject>) {
            fire(Action::Quit);
        }
    }
);

impl MenuTarget {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        unsafe { msg_send![Self::alloc(mtm), init] }
    }
}

struct MenuBarState {
    status_item: Retained<NSStatusItem>,
    context_menu: Retained<NSMenu>,
    _target: Retained<MenuTarget>,
}

thread_local! {
    static HANDLER: RefCell<Option<Box<dyn Fn(Action)>>> = const { RefCell::new(None) };
    static STATE: RefCell<Option<MenuBarState>> = const { RefCell::new(None) };
}

fn fire(action: Action) {
    HANDLER.with(|h| {
        if let Some(cb) = h.borrow().as_ref() {
            cb(action);
        }
    });
}

fn handle_status_click() {
    let Some(mtm) = MainThreadMarker::new() else { return };
    let app = NSApplication::sharedApplication(mtm);
    let is_right = app
        .currentEvent()
        .is_some_and(|ev| matches!(ev.r#type(), NSEventType::RightMouseUp | NSEventType::RightMouseDown));

    if is_right {
        STATE.with(|cell| {
            if let Some(st) = cell.borrow().as_ref() {
                #[allow(deprecated)]
                st.status_item.popUpStatusItemMenu(&st.context_menu);
            }
        });
        return;
    }

    let anchor = STATE.with(|cell| {
        let slot = cell.borrow();
        let st = slot.as_ref()?;
        let btn = st.status_item.button(mtm)?;
        let win = btn.window()?;
        let rect = win.frame();
        let screens = NSScreen::screens(mtm);
        let screen_h = screens.firstObject().map(|s| s.frame().size.height).unwrap_or(900.0);
        let mid_x = rect.origin.x + rect.size.width / 2.0;
        let bottom_y = screen_h - rect.origin.y;
        Some((mid_x, bottom_y))
    });

    if let Some((x, y)) = anchor {
        fire(Action::TogglePopover(x, y));
    } else {
        fire(Action::Show);
    }
}

pub fn init(on_action: impl Fn(Action) + 'static) {
    HANDLER.with(|h| {
        *h.borrow_mut() = Some(Box::new(on_action));
    });
}

fn make_item(
    mtm: MainThreadMarker,
    title: &str,
    action: objc2::runtime::Sel,
    target: &MenuTarget,
) -> Retained<NSMenuItem> {
    let ns_title = NSString::from_str(title);
    let empty = NSString::from_str("");
    let item = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &ns_title,
            Some(action),
            &empty,
        )
    };
    unsafe { item.setTarget(Some(target)) };
    item
}

pub fn set_visible(visible: bool) {
    let Some(mtm) = MainThreadMarker::new() else { return };
    STATE.with(|cell| {
        let mut slot = cell.borrow_mut();
        if !visible {
            if let Some(st) = slot.take() {
                let bar = NSStatusBar::systemStatusBar();
                bar.removeStatusItem(&st.status_item);
            }
            return;
        }
        if slot.is_some() {
            return;
        }

        let bar = NSStatusBar::systemStatusBar();
        let status_item = bar.statusItemWithLength(-1.0);
        let target = MenuTarget::new(mtm);

        if let Some(button) = status_item.button(mtm) {
            let png = include_bytes!("../../packaging/icons/menubar_template@2x.png");
            let data = NSData::with_bytes(png);
            if let Some(img) = NSImage::initWithData(NSImage::alloc(), &data) {
                img.setSize(NSSize::new(18.0, 18.0));
                img.setTemplate(true);
                button.setImage(Some(&img));
            } else {
                button.setTitle(&NSString::from_str("ЯМ"));
            }
            unsafe {
                button.setTarget(Some(&target));
                button.setAction(Some(sel!(onStatusClick:)));
            }
            button.sendActionOn(NSEventMask::LeftMouseUp | NSEventMask::RightMouseUp);
        }

        let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &NSString::from_str(""));
        menu.setAutoenablesItems(false);
        menu.addItem(&make_item(mtm, "Открыть окно", sel!(onShow:), &target));
        menu.addItem(&NSMenuItem::separatorItem(mtm));
        menu.addItem(&make_item(mtm, "Выход", sel!(onQuit:), &target));

        *slot = Some(MenuBarState {
            status_item,
            context_menu: menu,
            _target: target,
        });
    });
}

pub fn remove() {
    set_visible(false);
}
