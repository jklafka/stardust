import * as oauth from "oauth4webapi";

const google = {
  issuer: "https://accounts.google.com",
  authorization_endpoint: "https://accounts.google.com/o/oauth2/v2/auth",
  token_endpoint: "https://oauth2.googleapis.com/token",
  jwks_uri: "https://www.googleapis.com/oauth2/v3/certs",
};
const callback = url => url.origin + "/api/auth/callback";

export async function begin(env, url) {
  const state = oauth.generateRandomState();
  const nonce = oauth.generateRandomNonce();
  const verifier = oauth.generateRandomCodeVerifier();
  const params = new URLSearchParams({
    response_type: "code",
    client_id: env.GOOGLE_CLIENT_ID,
    redirect_uri: callback(url),
    scope: "openid",
    state,
    nonce,
    code_challenge: await oauth.calculatePKCECodeChallenge(verifier),
    code_challenge_method: "S256",
    prompt: "select_account",
  });
  return {
    location: google.authorization_endpoint + "?" + params,
    transaction: [state, nonce, verifier].join("."),
  };
}

export async function finish(env, url, transaction) {
  const [state, nonce, verifier] = (transaction || "").split(".");
  if (!state || !nonce || !verifier) throw new Error("Incomplete login");
  const client = { client_id: env.GOOGLE_CLIENT_ID, id_token_signed_response_alg: "RS256" };
  const params = oauth.validateAuthResponse(google, client, url.searchParams, state);
  const response = await oauth.authorizationCodeGrantRequest(
    google, client, oauth.ClientSecretPost(env.GOOGLE_CLIENT_SECRET),
    params, callback(url), verifier, { signal: AbortSignal.timeout(10000) },
  );
  const tokens = await oauth.processAuthorizationCodeResponse(google, client, response, {
    expectedNonce: nonce, requireIdToken: true,
  });
  await oauth.validateApplicationLevelSignature(google, response, {
    signal: AbortSignal.timeout(10000),
  });
  const claims = oauth.getValidatedIdTokenClaims(tokens);
  if (!claims.sub || (claims.azp !== undefined && claims.azp !== client.client_id)) {
    throw new Error("Invalid identity");
  }
  return claims.sub;
}
