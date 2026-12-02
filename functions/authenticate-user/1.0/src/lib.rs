//! Port of the v1 native function `authenticateUser`. It sends the `generateJwt` mutation to the
//! data-api with the username and the password, or with the user id, and returns the result.

use serde_json::{Map, Value};

use crate::betty_blocks_types::data_api::data_api::DataApi;
use crate::exports::betty_blocks::authenticate_user::authenticate_user::{
    AuthenticationProfileOption, Guest, JsonString,
};

wit_bindgen::generate!({ generate_all });

/// The kind of profile that authenticates with a username and a password. The other kinds
/// authenticate a user id.
const USERNAME_PASSWORD_KIND: &str = "usernamePassword";

const MUTATION: &str = r#"
    mutation($authenticationProfileId: String!, $userId: Int, $username: String, $password: String) {
      generateJwt(authProfileUuid: $authenticationProfileId, userId: $userId, username: $username, password: $password) {
        accessExpiresAt
        accessExpiresIn
        isValid
        jwtToken
        refreshExpiresAt
        refreshExpiresIn
        refreshToken
      }
    }
  "#;

struct AuthenticateUser;

impl Guest for AuthenticateUser {
    fn authenticate_user(
        data_api: &DataApi,
        authentication_profile: AuthenticationProfileOption,
    ) -> Result<JsonString, String> {
        authenticate(data_api, &authentication_profile)
    }
}

export! {AuthenticateUser}

/// The seam between the step and the data-api, so that the unit tests can replace the data-api.
trait GraphqlClient {
    fn request(&self, query: &str, variables: &str) -> Result<String, String>;
}

impl GraphqlClient for DataApi {
    fn request(&self, query: &str, variables: &str) -> Result<String, String> {
        DataApi::request(self, query, variables)
    }
}

fn authenticate(
    client: &impl GraphqlClient,
    authentication_profile: &AuthenticationProfileOption,
) -> Result<JsonString, String> {
    let variables = to_variables(authentication_profile);
    let response = client.request(MUTATION, &Value::Object(variables).to_string())?;

    read_generate_jwt(&response)
}

/// v1 sends `{username, password}` or `{userId}`, and JSON leaves out a value that is not set.
fn to_variables(authentication_profile: &AuthenticationProfileOption) -> Map<String, Value> {
    let mut variables = Map::new();
    variables.insert(
        "authenticationProfileId".to_string(),
        Value::from(authentication_profile.id.clone()),
    );

    let credentials = match authentication_profile.kind == USERNAME_PASSWORD_KIND {
        true => vec![
            (
                "username",
                authentication_profile.username.clone().map(Value::from),
            ),
            (
                "password",
                authentication_profile.password.clone().map(Value::from),
            ),
        ],
        false => vec![("userId", authentication_profile.user_id.map(Value::from))],
    };

    credentials
        .into_iter()
        .filter_map(|(name, value)| value.map(|value| (name.to_string(), value)))
        .for_each(|(name, value)| {
            variables.insert(name, value);
        });

    variables
}

/// v1 fails when the response has `errors`, and returns `data.generateJwt` otherwise.
fn read_generate_jwt(response: &str) -> Result<JsonString, String> {
    let response: Value = serde_json::from_str(response)
        .map_err(|_| "The data-api returned a response that is not JSON".to_string())?;

    if let Some(errors) = response.get("errors") {
        return Err(to_error_message(errors));
    }

    response
        .get("data")
        .filter(|data| data.is_object())
        .map(|data| data.get("generateJwt").unwrap_or(&Value::Null).to_string())
        .ok_or_else(|| "The data-api returned no data for generateJwt".to_string())
}

/// Only the messages of the GraphQL errors, not the full error objects.
fn to_error_message(errors: &Value) -> String {
    let messages: Vec<&str> = errors
        .as_array()
        .map(|errors| {
            errors
                .iter()
                .filter_map(|error| error.get("message").and_then(Value::as_str))
                .collect()
        })
        .unwrap_or_default();

    match messages.is_empty() {
        true => "The user could not be authenticated".to_string(),
        false => messages.join(", "),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    struct MockDataApi {
        response: Result<String, String>,
        requests: RefCell<Vec<(String, Value)>>,
    }

    impl MockDataApi {
        fn returning(response: Result<&str, &str>) -> Self {
            Self {
                response: response.map(str::to_string).map_err(str::to_string),
                requests: RefCell::new(Vec::new()),
            }
        }

        fn sent_variables(&self) -> Value {
            let requests = self.requests.borrow();
            assert_eq!(requests.len(), 1, "expected exactly one request");
            requests[0].1.clone()
        }
    }

    impl GraphqlClient for MockDataApi {
        fn request(&self, query: &str, variables: &str) -> Result<String, String> {
            let variables = serde_json::from_str(variables).expect("variables are JSON");
            self.requests
                .borrow_mut()
                .push((query.to_string(), variables));
            self.response.clone()
        }
    }

    const TOKEN_RESPONSE: &str = r#"{"data": {"generateJwt": {
        "accessExpiresAt": "2026-12-02T12:00:00Z",
        "accessExpiresIn": 7200,
        "isValid": true,
        "jwtToken": "access-token",
        "refreshExpiresAt": "2026-12-09T10:00:00Z",
        "refreshExpiresIn": 604800,
        "refreshToken": "refresh-token"
    }}}"#;

    fn profile(kind: &str) -> AuthenticationProfileOption {
        AuthenticationProfileOption {
            id: "profile-uuid".to_string(),
            kind: kind.to_string(),
            username: Some("john@example.com".to_string()),
            password: Some("secret".to_string()),
            user_id: Some(42),
        }
    }

    #[test]
    fn sends_the_username_and_the_password_for_a_username_password_profile() {
        let data_api = MockDataApi::returning(Ok(TOKEN_RESPONSE));

        authenticate(&data_api, &profile("usernamePassword")).unwrap();

        assert_eq!(
            data_api.sent_variables(),
            serde_json::json!({
                "authenticationProfileId": "profile-uuid",
                "username": "john@example.com",
                "password": "secret"
            })
        );
    }

    #[test]
    fn sends_the_user_id_for_another_profile_kind() {
        let data_api = MockDataApi::returning(Ok(TOKEN_RESPONSE));

        authenticate(&data_api, &profile("customAuthentication")).unwrap();

        assert_eq!(
            data_api.sent_variables(),
            serde_json::json!({"authenticationProfileId": "profile-uuid", "userId": 42})
        );
    }

    #[test]
    fn leaves_out_the_credentials_that_are_not_set() {
        let data_api = MockDataApi::returning(Ok(TOKEN_RESPONSE));
        let authentication_profile = AuthenticationProfileOption {
            user_id: None,
            ..profile("customAuthentication")
        };

        authenticate(&data_api, &authentication_profile).unwrap();

        assert_eq!(
            data_api.sent_variables(),
            serde_json::json!({"authenticationProfileId": "profile-uuid"})
        );
    }

    #[test]
    fn sends_the_generate_jwt_mutation() {
        let data_api = MockDataApi::returning(Ok(TOKEN_RESPONSE));

        authenticate(&data_api, &profile("usernamePassword")).unwrap();

        let query = data_api.requests.borrow()[0].0.clone();
        assert!(query.contains("generateJwt(authProfileUuid: $authenticationProfileId"));
    }

    #[test]
    fn returns_the_generate_jwt_object() {
        let data_api = MockDataApi::returning(Ok(TOKEN_RESPONSE));

        let result = authenticate(&data_api, &profile("usernamePassword")).unwrap();

        let token: Value = serde_json::from_str(&result).unwrap();
        assert_eq!(token["jwtToken"], "access-token");
        assert_eq!(token["refreshToken"], "refresh-token");
        assert_eq!(token["isValid"], true);
    }

    #[test]
    fn returns_null_when_generate_jwt_is_null() {
        let data_api = MockDataApi::returning(Ok(r#"{"data": {"generateJwt": null}}"#));

        let result = authenticate(&data_api, &profile("usernamePassword"));

        assert_eq!(result, Ok("null".to_string()));
    }

    #[test]
    fn fails_with_the_messages_of_the_graphql_errors() {
        let data_api = MockDataApi::returning(Ok(
            r#"{"data": null, "errors": [{"message": "Invalid credentials", "path": ["generateJwt"]}, {"message": "Second"}]}"#,
        ));

        let result = authenticate(&data_api, &profile("usernamePassword"));

        assert_eq!(result, Err("Invalid credentials, Second".to_string()));
    }

    #[test]
    fn fails_when_the_graphql_errors_have_no_message() {
        let data_api = MockDataApi::returning(Ok(r#"{"errors": []}"#));

        let result = authenticate(&data_api, &profile("usernamePassword"));

        assert_eq!(
            result,
            Err("The user could not be authenticated".to_string())
        );
    }

    #[test]
    fn fails_when_the_response_has_no_data() {
        let data_api = MockDataApi::returning(Ok(r#"{"data": null}"#));

        let result = authenticate(&data_api, &profile("usernamePassword"));

        assert_eq!(
            result,
            Err("The data-api returned no data for generateJwt".to_string())
        );
    }

    #[test]
    fn fails_when_the_response_is_not_json() {
        let data_api = MockDataApi::returning(Ok("<html>"));

        let result = authenticate(&data_api, &profile("usernamePassword"));

        assert_eq!(
            result,
            Err("The data-api returned a response that is not JSON".to_string())
        );
    }

    #[test]
    fn fails_with_the_error_of_the_data_api() {
        let data_api = MockDataApi::returning(Err("gRPC call failed"));

        let result = authenticate(&data_api, &profile("usernamePassword"));

        assert_eq!(result, Err("gRPC call failed".to_string()));
    }
}
