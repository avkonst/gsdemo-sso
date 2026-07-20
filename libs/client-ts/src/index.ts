export interface LoginResponse {
  token: string;
}

export interface VerifyResponse {
  valid: boolean;
}

export class SsoClient {
  private baseUrl: string;

  constructor(baseUrl: string) {
    this.baseUrl = baseUrl.replace(/\/+$/, "");
  }

  async login(): Promise<LoginResponse> {
    const res = await fetch(`${this.baseUrl}/login`, { method: "POST" });
    if (!res.ok) throw new Error(`SSO login failed: ${res.status}`);
    return res.json() as Promise<LoginResponse>;
  }

  async verify(token: string): Promise<VerifyResponse> {
    const res = await fetch(`${this.baseUrl}/verify`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ token }),
    });
    if (!res.ok) throw new Error(`SSO verify failed: ${res.status}`);
    return res.json() as Promise<VerifyResponse>;
  }
}
