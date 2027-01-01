//! foon on the AVB network: calls started on the interface Settings name, and on Linux offered through avb-endpointd.

use std::sync::Arc;

use avb_media::EntityId;

use super::Foon;
use crate::External;

/// The middle of foon's controller ID, beside plaa's 0xfc, triib's 0xfd and avb-endpointd's own.
const CONTROLLER_INSTANCE: u8 = 0xf9;

impl Foon {
    /// Starts calls on the interface Settings name while calls are on, else stops them, as at start and whenever those change.
    pub(crate) fn apply_avb(&mut self) {
        #[cfg(target_os = "macos")]
        {
            self.video_sending = None;
        }
        self.calling = None;
        self.avb = None;
        self.avb_error = None;
        self.avb_snapshot = Arc::new(avb_media::Snapshot::default());
        self.calls = tslan_av_calling::Snapshot::default();
        self.call_listing = false;
        self.ringer = None;
        self.avb_missing = crate::avb_helpers::missing();
        if !self.has_avb() {
            self.call_name_applied = None;
            return;
        }
        // Started at login, foon would only quit again with no menu bar item to stay in.
        #[cfg(target_os = "macos")]
        if !crate::paths::APP_STORE {
            crate::login_macos::follow(self.settings.calls && self.keeps_running());
        }
        self.offer_daemon();
        let Some(interface) = self.avb_interface() else {
            self.call_name_applied = None;
            return;
        };
        let name = self.call_name();
        self.call_name_applied = Some(name.clone());
        let config = avb_media::Config {
            interface: interface.clone(),
            controller_instance: CONTROLLER_INSTANCE,
            talker: false,
            // avb-endpointd's video input takes the call's pictures on Linux.
            video_input: cfg!(target_os = "linux"),
            // A Mac sends its camera from avb-media's own entity.
            video_output: cfg!(target_os = "macos"),
            call_name: Some(name),
            holds_wake_name: crate::holds_bus_name(),
        };
        match tslan_av_calling::start(config, || crate::post(External::Avb)) {
            Ok((network, calling)) => {
                calling.preview_from(self.previewed_computers());
                self.avb = Some(network);
                self.calling = Some(calling);
            }
            Err(error) => {
                self.avb_error = Some(crate::fl!(
                    "avb-could-not-start",
                    interface = interface,
                    error = error.to_string()
                ));
            }
        }
        self.list_callable();
    }

    /// Whether foon offers AVB calls here: the App Store's version does once the helper for them is installed.
    pub(crate) fn has_avb(&self) -> bool {
        crate::paths::AVB && (!crate::paths::APP_STORE || self.avb_missing.is_empty())
    }

    /// The interface calls are taken on, while they are on and can be.
    fn avb_interface(&self) -> Option<String> {
        let on = self.settings.calls && self.avb_missing.is_empty();
        self.settings.interface.clone().filter(|_| on)
    }

    /// Says which packages to install for AVB calls, where any is missing.
    pub(crate) fn avb_unavailable(&self) -> Option<String> {
        (!self.avb_missing.is_empty() && !crate::paths::APP_STORE)
            .then(|| crate::fl!("avb-not-installed", packages = self.avb_missing.join(" + ")))
    }

    /// Has avb-endpointd take calls for foon on the interface while calls are on, and give them up where it no longer should.
    fn offer_daemon(&mut self) {
        #[cfg(target_os = "linux")]
        {
            use avb_media::{CallOffer, VideoOutput, Wake};
            let wake = format!("dbus:{}", crate::activation::NAME);
            let wanted = self.avb_interface();
            if let Some(old) = self.offered_on.take()
                && Some(&old) != wanted.as_ref()
            {
                avb_media::configure_daemon(
                    &old,
                    false,
                    Wake::Keep,
                    VideoOutput::Keep,
                    CallOffer::Withdraw { wake: wake.clone() },
                );
                // foon lets go of the camera there; the output keeps it for other holders.
                self.camera = None;
            }
            if let Some(interface) = &wanted {
                avb_media::enable_daemon(interface);
                avb_media::configure_daemon(
                    interface,
                    true,
                    Wake::Keep,
                    VideoOutput::Keep,
                    CallOffer::Offer {
                        name: self.call_name(),
                        wake,
                        previews: true,
                    },
                );
                let device = self.settings.camera.clone();
                self.camera
                    .get_or_insert_with(|| crate::camera::Camera::start(interface.clone()))
                    .capture(device);
            }
            self.offered_on = wanted;
        }
    }

    /// Takes calls by the name Settings now give, where it changed.
    pub(crate) fn apply_call_name(&mut self) {
        if self.settings.calls
            && self.call_name_applied.as_deref() != Some(self.call_name().as_str())
        {
            self.apply_avb();
        }
    }

    pub(crate) fn avb_changed(&mut self) {
        if let Some(network) = &self.avb {
            self.avb_snapshot = Arc::new(network.snapshot());
        }
        if let Some(calling) = &self.calling {
            self.calls = calling.snapshot();
        }
    }
}

/// The id a player knows the pictures of a talker's video output by.
pub(crate) fn video_id((entity, index): (EntityId, u16)) -> String {
    format!("avb-video:{:016x}:{index}", entity.0)
}

/// The pictures of a talker's video, for a player, calling `seen` as each comes; watching stops as the player goes.
pub(crate) fn live_pictures(
    watching: avb_media::Watching,
    seen: impl Fn() + Send + 'static,
) -> scramble_media::LiveVideo {
    let mut next = watching.open();
    scramble_media::LiveVideo::new(Box::new(move |timeout| {
        let picture = next(timeout)?;
        seen();
        Some(match picture {
            avb_media::Watched::Coded(coded) => {
                scramble_media::LiveItem::Coded(scramble_media::LivePicture {
                    codec: match coded.codec {
                        avb_media::Codec::H264 => scramble_media::LiveCodec::H264,
                        avb_media::Codec::Mjpeg => scramble_media::LiveCodec::Mjpeg,
                    },
                    data: coded.data,
                    key: coded.key,
                    at: coded.at,
                })
            }
            avb_media::Watched::Raw(raw) => scramble_media::LiveItem::Raw(live_raw(&raw)),
        })
    }))
}

/// The `colorspace` of a raw video format in BT.709 (IEEE 1722 Table 43).
const RAW_BT709: u8 = 0x8;

/// A raw picture as a player shows it: whole once its last line is due, in the matrix its format names, BT.601 where it names only YCbCr.
fn live_raw(picture: &avb_media::rvf::Picture) -> scramble_media::LiveRaw {
    let planes = picture.planes();
    scramble_media::LiveRaw {
        width: u32::from(picture.format.width),
        height: u32::from(picture.format.height),
        sampling: match picture.packing {
            avb_media::Packing::Uyvy => scramble_media::Sampling::Yuv422,
            avb_media::Packing::Yuv420Pairs => scramble_media::Sampling::Yuv420,
        },
        y: planes.y,
        cb: planes.cb,
        cr: planes.cr,
        matrix: if picture.format.colorspace == RAW_BT709 {
            scramble_media::Matrix::Bt709
        } else {
            scramble_media::Matrix::Bt601
        },
        full_range: false,
        at: picture.last_at,
    }
}
