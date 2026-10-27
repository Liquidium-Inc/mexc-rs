use crate::spot::v3::{ApiResponse, ApiResult};
use crate::spot::MexcSpotApiClientWithAuthentication;
use async_trait::async_trait;
use chrono::{DateTime, Utc};

/// One coin and the networks it can move on.
#[derive(Debug, serde::Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CoinConfig {
    pub coin: String,
    #[serde(default, rename = "Name")]
    pub name: Option<String>,
    #[serde(default)]
    pub network_list: Vec<CoinNetworkConfig>,
}

/// The deposit and withdrawal terms of one coin on one network. Amounts are
/// decimal strings, as MEXC sends them.
#[derive(Debug, serde::Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CoinNetworkConfig {
    pub coin: String,
    #[serde(default)]
    pub network: Option<String>,
    /// The network name the withdrawal endpoint takes as `netWork`.
    #[serde(default, rename = "netWork")]
    pub net_work: Option<String>,
    #[serde(default)]
    pub deposit_enable: bool,
    #[serde(default)]
    pub withdraw_enable: bool,
    #[serde(default)]
    pub withdraw_fee: Option<String>,
    #[serde(default)]
    pub withdraw_min: Option<String>,
    #[serde(default)]
    pub withdraw_max: Option<String>,
    #[serde(default)]
    pub contract: Option<String>,
}

#[async_trait]
pub trait CoinConfigEndpoint {
    /// Every coin's network terms, withdrawal fees included.
    async fn get_coin_config(&self) -> ApiResult<Vec<CoinConfig>>;
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoinConfigQuery {
    pub recv_window: Option<u64>,
    #[serde(with = "chrono::serde::ts_milliseconds")]
    pub timestamp: DateTime<Utc>,
}

#[async_trait]
impl CoinConfigEndpoint for MexcSpotApiClientWithAuthentication {
    async fn get_coin_config(&self) -> ApiResult<Vec<CoinConfig>> {
        let endpoint = format!("{}/api/v3/capital/config/getall", self.endpoint.as_ref());
        let query = self.sign_query(CoinConfigQuery {
            recv_window: None,
            timestamp: Utc::now(),
        })?;
        let response = self
            .reqwest_client
            .get(endpoint)
            .query(&query)
            .send()
            .await?;
        let api_response = response.json::<ApiResponse<Vec<CoinConfig>>>().await?;
        let output = api_response.into_api_result()?;

        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coin_config_reads_the_documented_shape() {
        let body = r#"[{
            "coin": "ETH",
            "Name": "Ethereum",
            "networkList": [{
                "coin": "ETH",
                "depositEnable": true,
                "minConfirm": 64,
                "Name": "Ethereum",
                "network": "Ethereum(ERC20)",
                "netWork": "ETH",
                "withdrawEnable": true,
                "withdrawFee": "0.001500000000000000",
                "withdrawIntegerMultiple": null,
                "withdrawMax": "100.000000000000000000",
                "withdrawMin": "0.005000000000000000",
                "sameAddress": false,
                "contract": "",
                "withdrawTips": null,
                "depositTips": null
            }]
        }]"#;

        let config: Vec<CoinConfig> = serde_json::from_str(body).expect("documented shape");
        let network = &config[0].network_list[0];
        assert_eq!(config[0].coin, "ETH");
        assert_eq!(network.net_work.as_deref(), Some("ETH"));
        assert_eq!(network.withdraw_fee.as_deref(), Some("0.001500000000000000"));
        assert!(network.withdraw_enable);
    }

    #[tokio::test]
    async fn test_get_coin_config() {
        let client = MexcSpotApiClientWithAuthentication::new_for_test();
        let result = client.get_coin_config().await;
        assert!(result.is_ok());
    }
}
