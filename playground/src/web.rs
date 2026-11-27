//! The playground has no network: every connection fails the way an unknown host does.
use crate::http::{Fail, Network, Serve, Sockets, Table};

pub struct System;

pub fn network() -> System {
    System
}

pub fn catch_stop(_release: bool) {}

impl Network for System {
    type Link = ();
    fn open(&mut self, _: &str, _: u16, _: bool, _: u64) -> Result<(), Fail> {
        Err(Fail::NoHost)
    }
    fn send(&mut self, _: &mut (), _: &[u8]) -> Result<(), Fail> {
        Err(Fail::Broken)
    }
    fn receive(&mut self, _: &mut (), _: &mut [u8]) -> Result<usize, Fail> {
        Err(Fail::Broken)
    }
    fn wake(&mut self, _: &()) {}
    fn close(&mut self, _: ()) {}
}

impl Serve for System {
    type Listener = ();
    type Datagram = ();
    fn listen(&mut self, _: u16, _: bool) -> Option<()> {
        None
    }
    fn accept(&mut self, _: &mut (), _: u64) -> Option<((), [u8; 4])> {
        None
    }
    fn ready(&mut self, _: &(), links: &[()]) -> Vec<bool> {
        vec![false; links.len() + 1]
    }
    fn addresses(&mut self) -> Vec<(String, [u8; 4])> {
        vec![]
    }
    fn stop(&mut self, _: ()) {}
    fn port(&mut self, _: &()) -> u16 {
        0
    }
    fn datagram_port(&mut self, _: &()) -> u16 {
        0
    }
    fn udp(&mut self, _: u16, _: bool, _: u64) -> Option<()> {
        None
    }
    fn send_to(&mut self, _: &(), _: &str, _: u16, _: &[u8]) -> Result<(), Fail> {
        Err(Fail::NoHost)
    }
    fn receive_from(&mut self, _: &(), _: &mut [u8]) -> Result<(usize, [u8; 4], u16), Fail> {
        Err(Fail::Broken)
    }
    fn close_datagram(&mut self, _: ()) {}
}

impl Sockets for System {
    type Tls = System;
    fn plain() -> System {
        System
    }
    fn tls() -> System {
        System
    }
    fn table<R>(f: impl FnOnce(&mut Table<System>) -> R) -> R {
        let mut table = Table::new();
        f(&mut table)
    }
    fn nap() {}
}
