use std::rc::Rc;

use gtk::glib::clone;
use gtk::prelude::*;

use crate::controller::PlayerController;
use crate::queue::{Queue, Song};

/// Scrollable list of the queue; activating a row plays it.
pub fn queue_list(queue: &Queue, controller: &Rc<PlayerController>) -> gtk::ScrolledWindow {
    let factory = gtk::SignalListItemFactory::new();

    factory.connect_setup(|_, item| {
        let title = gtk::Label::builder()
            .halign(gtk::Align::Start)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build();
        let artist = gtk::Label::builder()
            .halign(gtk::Align::Start)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .css_classes(["dim-label", "caption"])
            .build();

        let row = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .margin_top(6)
            .margin_bottom(6)
            .margin_start(12)
            .margin_end(12)
            .build();
        row.append(&title);
        row.append(&artist);

        item.downcast_ref::<gtk::ListItem>()
            .expect("factory item should be a ListItem")
            .set_child(Some(&row));
    });

    factory.connect_bind(|_, item| {
        let item = item
            .downcast_ref::<gtk::ListItem>()
            .expect("factory item should be a ListItem");
        let song = item
            .item()
            .and_downcast::<Song>()
            .expect("queue model should hold Songs");
        let row = item
            .child()
            .and_downcast::<gtk::Box>()
            .expect("row should be the Box from setup");

        let title = row.first_child().and_downcast::<gtk::Label>().unwrap();
        title.set_text(&song.title());
        let artist = title.next_sibling().and_downcast::<gtk::Label>().unwrap();
        artist.set_text(&song.artist());
        artist.set_visible(!song.artist().is_empty());
    });

    let selection = gtk::NoSelection::new(Some(queue.model().clone()));
    let list = gtk::ListView::builder()
        .model(&selection)
        .factory(&factory)
        .single_click_activate(true)
        .build();

    list.connect_activate(clone!(
        #[strong(rename_to = controller)]
        controller,
        move |_, position| controller.play_index(position)
    ));

    gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .child(&list)
        .build()
}
