use std::collections::HashMap;
#[derive(Debug,PartialEq)] 
pub enum Method {
    GET,
    POST,
    Uninitialized,
}


impl From<&str> for Method {
    fn from(s: &str) -> Method {
        match s {
            "GET" => Method::GET,
            "POST" => Method::POST,
            _ => Method::Uninitialized,
        }
    }
}


#[derive(Debug,PartialEq)]
pub enum Version {
    HTTPv1_1,
    HTTPv2_0,
    Uninitialized,
}


impl From<&str> for Version {
    fn from(s: &str) -> Version {
        match s {
            "HTTP/1.1" => Version::HTTPv1_1,
            "HTTP/2.0" => Version::HTTPv2_0,
            _ => Version::Uninitialized,
        }
    }
}

#[derive(Debug,PartialEq)]
pub enum Resource {
    Path(String), // 资源路径
}

#[derive(Debug)]
pub struct HttpRequest {
    pub method: Method,
    pub version: Version,
    pub resource: Resource,
    pub headers: HashMap<String, String>,
    pub msg_body: String,
}

impl From<String> for HttpRequest {
    fn from(req: String) -> Self {
        let mut parsed_method = Method::Uninitialized;
        let mut parsed_version = Version::HTTPv1_1;
        let mut parsed_resource = Resource::Path("".to_string());
        let mut parsed_headers = HashMap::new();
        let mut parsed_msg_body = "";

        for line in req.lines(){
            if line.contains("HTTP"){
                let (method,resource,version) = process_res_line(line);
                parsed_method = method;
                parsed_resource = resource;
                parsed_version = version;
            } else if line.contains(":"){
                let (key,value) = process_header_line(line);
                parsed_headers.insert(key,value);
            }else if line.len() == 0{
                //空行，消息体开始
            } else {
                parsed_msg_body = line;
            }
        }
        HttpRequest {
            method: parsed_method,
            version: parsed_version,
            resource: parsed_resource,
            headers: parsed_headers,
            msg_body: parsed_msg_body.to_string(),
        }
    }
}


fn process_res_line(s: &str) -> (Method, Resource, Version) {
    let mut words = s.split_whitespace();
    let method = words.next().unwrap();
    let resource = words.next().unwrap();
    let version = words.next().unwrap();

    (
        method.into(),
        Resource::Path(resource.to_string()),
        version.into(),
    )
}
fn process_header_line(s: &str) -> (String, String) {
    let mut header_items = s.split(":");
    let mut key = String::from("");
    let mut value = String::from("");
    if let Some(k) = header_items.next() {
        key = k.to_string();
    }
    if let Some(v) = header_items.next() {
        value = v.to_string();  
    }


    (key, value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_method_from_str() {
        let m: Method = "GET".into(); //Rust看到之前的From会自动反向类型转换，字符串转换为Method枚举变量
    }

    #[test]
    fn test_version_enum() {
        let v: Version = "HTTP/1.1".into();
        assert_eq!(v, Version::HTTPv1_1);
    }
    #[test]
    fn test_read_http() {
        let s: String = String::from("GET /hello HTTP/1.1\r\nHost: localhost:3000\r\nUser-Agent: curl/7.64.1\r\nAccept: */*\r\n\r\n");
        let mut headers_expected = HashMap::new();
        headers_expected.insert("Host".into(), " localhost".into());
        headers_expected.insert("Accept".into(), " */*".into());
        headers_expected.insert("User-Agent".into(), " curl/7.64.1".into());
        let req: HttpRequest = s.into();

        assert_eq!(Method::GET, req.method);
        assert_eq!(Version::HTTPv1_1, req.version);
        assert_eq!(Resource::Path("/hello".into()), req.resource);
        assert_eq!(headers_expected, req.headers); 
    }
}