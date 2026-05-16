import { json } from "@sveltejs/kit";
import type { RequestHandler } from "./$types";
import {
  OAUTH_CALLBACK_PATH,
  OAUTH_CLIENT_METADATA_PATH,
  OAUTH_CLIENT_NAME,
  OAUTH_SCOPE,
} from "$lib/oauth-config";

export const GET: RequestHandler = ({ url }) => {
  return json({
    client_id: `${url.origin}${OAUTH_CLIENT_METADATA_PATH}`,
    client_name: OAUTH_CLIENT_NAME,
    client_uri: url.origin,
    redirect_uris: [`${url.origin}${OAUTH_CALLBACK_PATH}`],
    scope: OAUTH_SCOPE,
    grant_types: ["authorization_code", "refresh_token"],
    response_types: ["code"],
    token_endpoint_auth_method: "none",
    application_type: "web",
    dpop_bound_access_tokens: true,
  });
};
