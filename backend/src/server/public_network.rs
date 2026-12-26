use std::{
    io,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    time::Duration,
};

use reqwest::{
    Client,
    dns::{Addrs, Name, Resolve, Resolving},
    redirect::{Action, Attempt, Policy},
};
use thiserror::Error;
use url::{Host, Url};

use super::configuration::NetworkAccess;

const MAXIMUM_REDIRECTS: usize = 5;

#[derive(Debug, Error)]
pub enum HttpClientError {
    #[error("This server only allows public addresses")]
    PrivateAddressBlocked,
    #[error(transparent)]
    Unusable(#[from] reqwest::Error),
}

struct PublicAddressResolver;

impl Resolve for PublicAddressResolver {
    fn resolve(&self, name: Name) -> Resolving {
        Box::pin(async move {
            let public_addresses: Vec<SocketAddr> = tokio::net::lookup_host((name.as_str(), 0))
                .await?
                .filter(|address| is_public_address(address.ip()))
                .collect();
            if public_addresses.is_empty() {
                return Err(io::Error::other("the host has no public address").into());
            }
            Ok(Box::new(public_addresses.into_iter()) as Addrs)
        })
    }
}

pub fn create_http_client(
    url: &Url,
    network_access: NetworkAccess,
    timeout: Duration,
) -> Result<Client, HttpClientError> {
    let builder = Client::builder().timeout(timeout);
    let builder = match network_access {
        NetworkAccess::Unrestricted => builder.redirect(Policy::none()),
        NetworkAccess::PublicOnly if has_private_address(url) => {
            return Err(HttpClientError::PrivateAddressBlocked);
        }
        NetworkAccess::PublicOnly => builder
            .no_proxy()
            .dns_resolver(PublicAddressResolver)
            .redirect(Policy::custom(follow_public_redirect)),
    };
    Ok(builder.build()?)
}

fn follow_public_redirect(attempt: Attempt) -> Action {
    if attempt.previous().len() > MAXIMUM_REDIRECTS || has_private_address(attempt.url()) {
        attempt.stop()
    } else {
        attempt.follow()
    }
}

fn has_private_address(url: &Url) -> bool {
    match url.host() {
        Some(Host::Ipv4(address)) => !is_public_address(address.into()),
        Some(Host::Ipv6(address)) => !is_public_address(address.into()),
        Some(Host::Domain(_)) => false,
        None => true,
    }
}

fn is_public_address(address: IpAddr) -> bool {
    match address.to_canonical() {
        IpAddr::V4(address) => is_public_ipv4_address(address),
        IpAddr::V6(address) => is_public_ipv6_address(address),
    }
}

fn is_public_ipv4_address(address: Ipv4Addr) -> bool {
    let [first, second, third, _] = address.octets();
    let is_shared_address = first == 100 && (64..128).contains(&second);
    let is_protocol_assignment = first == 192 && second == 0 && third == 0;
    let is_benchmarking_address = first == 198 && (18..20).contains(&second);
    let is_reserved = first == 0 || first >= 240;

    !(address.is_private()
        || address.is_loopback()
        || address.is_link_local()
        || address.is_multicast()
        || address.is_documentation()
        || is_shared_address
        || is_protocol_assignment
        || is_benchmarking_address
        || is_reserved)
}

fn is_public_ipv6_address(address: Ipv6Addr) -> bool {
    let [first, second, ..] = address.segments();
    let is_global_unicast = (0x2000..0x4000).contains(&first);
    let is_documentation = first == 0x2001 && second == 0xdb8;
    let embeds_ipv4_address = first == 0x2002 || (first == 0x2001 && second == 0);

    is_global_unicast && !is_documentation && !embeds_ipv4_address
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_addresses_are_not_public() {
        for address in [
            "127.0.0.1",
            "10.1.2.3",
            "172.16.0.1",
            "192.168.1.1",
            "169.254.169.254",
            "100.64.0.1",
            "0.0.0.0",
            "::1",
            "fd00::1",
            "fe80::1",
            "::ffff:127.0.0.1",
            "64:ff9b::7f00:1",
        ] {
            assert!(!is_public_address(address.parse().unwrap()), "{address}");
        }
    }

    #[test]
    fn internet_addresses_are_public() {
        for address in ["1.1.1.1", "2606:4700:4700::1111"] {
            assert!(is_public_address(address.parse().unwrap()), "{address}");
        }
    }

    #[test]
    fn private_address_literals_are_rejected_in_public_only_mode() {
        let base_url = Url::parse("http://[::1]:11434/v1").unwrap();
        let result =
            create_http_client(&base_url, NetworkAccess::PublicOnly, Duration::from_secs(1));
        assert!(matches!(
            result,
            Err(HttpClientError::PrivateAddressBlocked)
        ));
    }
}
