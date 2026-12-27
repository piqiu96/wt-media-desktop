//! The client for Cloud.

use super::{build_client, build_client_without_proxy, is_loopback_url};
use crate::config::DesktopConfig;
use reqwest::{Client, RequestBuilder};

pub struct CloudClient {
    proxied: Client,
    direct: Client,
}

impl CloudClient {
    pub fn new(config: &DesktopConfig) -> Self {
        Self {
            proxied: build_client(config),
            direct: build_client_without_proxy(config),
        }
    }

    pub fn get(&self, url: &str) -> RequestBuilder {
        self.client_for(url).get(url)
    }

    fn client_for(&self, url: &str) -> &Client {
        if is_loopback_url(url) {
            &self.direct
        } else {
            &self.proxied
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{load_with, Environment, PRODUCTION_TOML};
    use std::collections::BTreeMap;

    fn client() -> CloudClient {
        let config = load_with(&BTreeMap::new(), PRODUCTION_TOML, Environment::Production)
            .expect("the shipped resource must load");
        CloudClient::new(&config)
    }

    /// A Cloud URL that stays on this machine skips the system proxy, and one
    /// that leaves it keeps it.
    ///
    /// This test locks the **choice**; the tests in `http` lock the two builders
    /// it chooses between. Neither substitutes for the other — a correct pair of
    /// clients wired to the wrong branch is exactly the shape of the bug this
    /// change fixes. Pointer identity is used because it is exact: there is no
    /// string to match and nothing to normalise away.
    #[test]
    fn a_loopback_cloud_url_is_sent_without_the_system_proxy() {
        let cloud = client();

        for local in [
            "http://127.0.0.1:8188/api/v1/nodes",
            "http://localhost:8188/api/v1/nodes",
        ] {
            assert!(
                std::ptr::eq(cloud.client_for(local), &cloud.direct),
                "{local} is on this machine and must not be proxied"
            );
        }

        for remote in [
            "https://cloud.example.test/api/v1/nodes",
            "http://192.168.1.10:8188/api/v1/nodes",
        ] {
            assert!(
                std::ptr::eq(cloud.client_for(remote), &cloud.proxied),
                "{remote} leaves this machine and keeps the system proxy"
            );
        }
    }
}
