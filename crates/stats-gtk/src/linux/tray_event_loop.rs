use std::rc::Rc;

use async_channel::Receiver;
use gtk::glib;
use ksni::blocking::Handle;

use crate::linux::{OverviewWindow, StatsTray, TrayEvent};

pub struct TrayEventLoop;

impl TrayEventLoop {
    pub fn spawn(
        window: OverviewWindow,
        receiver: Receiver<TrayEvent>,
        tray: Rc<Handle<StatsTray>>,
    ) {
        glib::spawn_future_local(Self::run(window, receiver, tray));
    }

    async fn run(
        window: OverviewWindow,
        receiver: Receiver<TrayEvent>,
        tray: Rc<Handle<StatsTray>>,
    ) {
        while let Ok(event) = receiver.recv().await {
            window.handle(event);
        }
        tray.shutdown().wait();
    }
}
