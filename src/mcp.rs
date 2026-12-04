use crate::conv::{self, ConvCategory, ConvResult};
use crate::expand;
use crate::inspect::NetworkInfo;
use crate::mask::bits_address;
use crate::op;
use ip_network::Ipv4Network;
use rmcp::{
    handler::server::wrapper::{Json, Parameters},
    schemars, tool, tool_router, ErrorData,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::net::Ipv4Addr;
use std::str::FromStr;

#[derive(Debug, Clone, Default)]
pub struct Ip2binMcpServer;

#[derive(Debug, Deserialize, JsonSchema, Default)]
pub struct MaskParams {
    #[schemars(description = "Prefix length (0-32)")]
    pub bit: u8,
}

#[derive(Debug, Deserialize, JsonSchema, Default)]
pub struct InspectParams {
    #[schemars(description = "IPv4 CIDR notation (e.g. 192.168.1.0/24)")]
    pub cidr: String,
}

#[derive(Debug, Deserialize, JsonSchema, Default)]
pub struct ExpandParams {
    #[schemars(description = "IPv4 CIDR notation (e.g. 192.168.1.0/24)")]
    pub cidr: String,
    #[schemars(description = "Optional subnet prefix length to expand into (0-32)")]
    pub prefix: Option<u8>,
}

#[derive(Debug, Deserialize, JsonSchema, Default)]
pub struct InParams {
    #[schemars(description = "IPv4 CIDR notation (e.g. 192.168.1.0/24)")]
    pub cidr: String,
    #[schemars(description = "IPv4 address (e.g. 192.168.1.5)")]
    pub address: String,
}

#[derive(Debug, Deserialize, JsonSchema, Default)]
pub struct ConvParams {
    #[schemars(description = "Format category of input: 'bin', 'dec', 'int', 'abbrev', or 'dbin'")]
    pub category: ConvCategory,
    #[schemars(description = "Target representation to convert")]
    pub target: String,
}

#[derive(Debug, Deserialize, JsonSchema, Default)]
pub struct OpNotParams {
    #[schemars(description = "IPv4 address")]
    pub address: String,
}

#[derive(Debug, Deserialize, JsonSchema, Default)]
pub struct OpShiftParams {
    #[schemars(description = "IPv4 address")]
    pub address: String,
    #[schemars(description = "Shift bit count (0-32)")]
    pub bit: u8,
}

#[derive(Debug, Deserialize, JsonSchema, Default)]
pub struct OpBitwiseParams {
    #[schemars(description = "List of IPv4 addresses")]
    pub addresses: Vec<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct MaskResult {
    pub mask: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ExpandResult {
    pub items: Vec<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ContainsResult {
    pub contains: bool,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct AddressResult {
    pub address: String,
}

#[tool_router(server_handler)]
impl Ip2binMcpServer {
    #[tool(
        description = "Get subnet mask address for a given prefix bit length",
        annotations(read_only_hint = true, idempotent_hint = true, open_world_hint = false)
    )]
    fn mask(
        &self,
        Parameters(params): Parameters<MaskParams>,
    ) -> Result<Json<MaskResult>, ErrorData> {
        let addr =
            bits_address(params.bit).map_err(|e| ErrorData::invalid_params(e.to_string(), None))?;
        Ok(Json(MaskResult {
            mask: addr.to_string(),
        }))
    }

    #[tool(
        description = "Inspect an IPv4 CIDR block and return detailed network information",
        annotations(read_only_hint = true, idempotent_hint = true, open_world_hint = false)
    )]
    fn inspect(
        &self,
        Parameters(params): Parameters<InspectParams>,
    ) -> Result<Json<NetworkInfo>, ErrorData> {
        let cidr = Ipv4Network::from_str(&params.cidr)
            .map_err(|e| ErrorData::invalid_params(format!("Invalid CIDR: {e}"), None))?;
        Ok(Json(NetworkInfo::from(cidr)))
    }

    #[tool(
        description = "Expand an IPv4 CIDR block into host addresses or subnets",
        annotations(read_only_hint = true, idempotent_hint = true, open_world_hint = false)
    )]
    fn expand(
        &self,
        Parameters(params): Parameters<ExpandParams>,
    ) -> Result<Json<ExpandResult>, ErrorData> {
        let cidr = Ipv4Network::from_str(&params.cidr)
            .map_err(|e| ErrorData::invalid_params(format!("Invalid CIDR: {e}"), None))?;
        let items = expand::expand(cidr, params.prefix)
            .map_err(|e| ErrorData::invalid_params(e.to_string(), None))?;
        Ok(Json(ExpandResult { items }))
    }

    #[tool(
        description = "Check if an IPv4 CIDR block contains a given IPv4 address",
        annotations(read_only_hint = true, idempotent_hint = true, open_world_hint = false)
    )]
    fn contains(
        &self,
        Parameters(params): Parameters<InParams>,
    ) -> Result<Json<ContainsResult>, ErrorData> {
        let cidr = Ipv4Network::from_str(&params.cidr)
            .map_err(|e| ErrorData::invalid_params(format!("Invalid CIDR: {e}"), None))?;
        let address = Ipv4Addr::from_str(&params.address)
            .map_err(|e| ErrorData::invalid_params(format!("Invalid address: {e}"), None))?;

        Ok(Json(ContainsResult {
            contains: cidr.contains(address),
        }))
    }

    #[tool(
        description = "Convert an IPv4 address between binary, decimal, integer, abbreviated binary, and dotted binary representations",
        annotations(read_only_hint = true, idempotent_hint = true, open_world_hint = false)
    )]
    fn conv(
        &self,
        Parameters(params): Parameters<ConvParams>,
    ) -> Result<Json<ConvResult>, ErrorData> {
        let res = conv::conv(params.category, &params.target)
            .map_err(|e| ErrorData::invalid_params(format!("Conversion error: {e}"), None))?;
        Ok(Json(res))
    }

    #[tool(
        description = "Bitwise AND operation across multiple IPv4 addresses",
        annotations(read_only_hint = true, idempotent_hint = true, open_world_hint = false)
    )]
    fn op_and(
        &self,
        Parameters(params): Parameters<OpBitwiseParams>,
    ) -> Result<Json<AddressResult>, ErrorData> {
        let addrs = op::parse_addrs(&params.addresses)
            .map_err(|e| ErrorData::invalid_params(e.to_string(), None))?;
        let res = op::op_and(&addrs).map_err(|e| ErrorData::invalid_params(e.to_string(), None))?;
        Ok(Json(AddressResult {
            address: res.to_string(),
        }))
    }

    #[tool(
        description = "Bitwise OR operation across multiple IPv4 addresses",
        annotations(read_only_hint = true, idempotent_hint = true, open_world_hint = false)
    )]
    fn op_or(
        &self,
        Parameters(params): Parameters<OpBitwiseParams>,
    ) -> Result<Json<AddressResult>, ErrorData> {
        let addrs = op::parse_addrs(&params.addresses)
            .map_err(|e| ErrorData::invalid_params(e.to_string(), None))?;
        let res = op::op_or(&addrs).map_err(|e| ErrorData::invalid_params(e.to_string(), None))?;
        Ok(Json(AddressResult {
            address: res.to_string(),
        }))
    }

    #[tool(
        description = "Bitwise XOR operation across multiple IPv4 addresses",
        annotations(read_only_hint = true, idempotent_hint = true, open_world_hint = false)
    )]
    fn op_xor(
        &self,
        Parameters(params): Parameters<OpBitwiseParams>,
    ) -> Result<Json<AddressResult>, ErrorData> {
        let addrs = op::parse_addrs(&params.addresses)
            .map_err(|e| ErrorData::invalid_params(e.to_string(), None))?;
        let res = op::op_xor(&addrs).map_err(|e| ErrorData::invalid_params(e.to_string(), None))?;
        Ok(Json(AddressResult {
            address: res.to_string(),
        }))
    }

    #[tool(
        description = "Bitwise NOT operation on an IPv4 address",
        annotations(read_only_hint = true, idempotent_hint = true, open_world_hint = false)
    )]
    fn op_not(
        &self,
        Parameters(params): Parameters<OpNotParams>,
    ) -> Result<Json<AddressResult>, ErrorData> {
        let addr = Ipv4Addr::from_str(&params.address)
            .map_err(|e| ErrorData::invalid_params(format!("Invalid address: {e}"), None))?;
        let res = op::op_not(addr);
        Ok(Json(AddressResult {
            address: res.to_string(),
        }))
    }

    #[tool(
        description = "Bitwise left-shift operation on an IPv4 address",
        annotations(read_only_hint = true, idempotent_hint = true, open_world_hint = false)
    )]
    fn op_ls(
        &self,
        Parameters(params): Parameters<OpShiftParams>,
    ) -> Result<Json<AddressResult>, ErrorData> {
        let addr = Ipv4Addr::from_str(&params.address)
            .map_err(|e| ErrorData::invalid_params(format!("Invalid address: {e}"), None))?;
        let res = op::op_ls(addr, params.bit)
            .map_err(|e| ErrorData::invalid_params(e.to_string(), None))?;
        Ok(Json(AddressResult {
            address: res.to_string(),
        }))
    }

    #[tool(
        description = "Bitwise right-shift operation on an IPv4 address",
        annotations(read_only_hint = true, idempotent_hint = true, open_world_hint = false)
    )]
    fn op_rs(
        &self,
        Parameters(params): Parameters<OpShiftParams>,
    ) -> Result<Json<AddressResult>, ErrorData> {
        let addr = Ipv4Addr::from_str(&params.address)
            .map_err(|e| ErrorData::invalid_params(format!("Invalid address: {e}"), None))?;
        let res = op::op_rs(addr, params.bit)
            .map_err(|e| ErrorData::invalid_params(e.to_string(), None))?;
        Ok(Json(AddressResult {
            address: res.to_string(),
        }))
    }
}

pub async fn run_mcp_server() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use rmcp::serve_server;
    use rmcp::transport::io::stdio;
    let server = Ip2binMcpServer;
    let service = serve_server(server, stdio()).await?;
    service.waiting().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tool_annotations() {
        let tools = Ip2binMcpServer::tool_router().list_all();
        let expected_names = [
            "mask", "inspect", "expand", "contains", "conv", "op_and", "op_or", "op_xor", "op_not",
            "op_ls", "op_rs",
        ];
        assert_eq!(tools.len(), expected_names.len());
        for name in expected_names {
            let tool = tools
                .iter()
                .find(|t| t.name == name)
                .unwrap_or_else(|| panic!("missing tool {name}"));
            let annotations = tool
                .annotations
                .as_ref()
                .unwrap_or_else(|| panic!("missing annotations on tool {name}"));
            assert_eq!(annotations.read_only_hint, Some(true), "{name}");
            assert_eq!(annotations.idempotent_hint, Some(true), "{name}");
            assert_eq!(annotations.open_world_hint, Some(false), "{name}");
            assert!(annotations.destructive_hint.is_none(), "{name}");
            assert!(annotations.title.is_none(), "{name}");
        }
    }
}
