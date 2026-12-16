use std::rc::Rc;

use async_channel::Receiver;
use gtk::glib;
use ksni::blocking::Handle;

use crate::linux::{OverviewWindow, SwarxTray, TrayEvent};

pub struct TrayEventLoop;

impl TrayEventLoop {
    pub fn spawn(
        window: OverviewWindow,
        receiver: Receiver<TrayEvent>,
        tray: Rc<Handle<SwarxTray>>,
    ) {
        glib::spawn_future_local(Self::run(window, receiver, tray));
    }

    async fn run(
        window: OverviewWindow,
        receiver: Receiver<TrayEvent>,
        tray: Rc<Handle<SwarxTray>>,
    ) {
        while let Ok(event) = receiver.recv().await {
            window.handle(event);
        }
        tray.shutdown().wait();
    }
}
