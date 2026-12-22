export type Staff = { id: string; name: string; email: string };
export type Session = {
  access_token: string;
  user: Staff & { role: "ADMIN" | "STAFF" };
};
export type Task = {
  id: string;
  title: string;
  description?: string | null;
  priority: string;
  status: string;
  assigned_to: string | null;
  created_at?: string;
};
export type CacheInfo = { hit: boolean };
export class ApiError extends Error {
  constructor(
    public status: number,
    message: string,
  ) {
    super(message);
  }
}
async function request<T>(
  path: string,
  token?: string,
  data?: unknown,
): Promise<T> {
  const headers = new Headers({ Accept: "application/json" });
  if (token) headers.set("Authorization", "Bearer " + token);
  if (data !== undefined) headers.set("Content-Type", "application/json");
  const response = await fetch("/api" + path, {
    headers,
    method: data === undefined ? "GET" : "POST",
    body: JSON.stringify(data),
    signal: AbortSignal.timeout(15000),
    cache: "no-store",
  }).catch(() => {
    throw new Error(
      "Cannot reach the API. Check the Rust server and try again.",
    );
  });
  const body = await response.json().catch(() => null);
  if (!response.ok)
    throw new ApiError(
      response.status,
      body?.error?.message ||
        "Request failed (HTTP " +
          response.status +
          "). Check your input and API connection.",
    );
  if (!body) throw new Error("Unexpected API response.");
  return body;
}
export const api = {
  seed: () => request<{ created: number }>("/seed/users", undefined, {}),
  login: (email: string, password: string) =>
    request<{ login_challenge_id: string }>("/auth/login", undefined, {
      email,
      password,
    }),
  mail: () =>
    request<{ login_challenge_id: string; code: string }>(
      "/dev/email-logs/latest",
    ),
  verify: (login_challenge_id: string, code: string) =>
    request<Session>("/auth/verify-2fa", undefined, {
      login_challenge_id,
      code,
    }),
  all: (token: string) => request<{ tasks: Task[] }>("/tasks", token),
  staff: (token: string) => request<{ staff: Staff[] }>("/users/staff", token),
  mine: (token: string) =>
    request<{ tasks: Task[]; cache: CacheInfo }>("/tasks/view-my-tasks", token),
  create: (
    token: string,
    title: string,
    description: string,
    priority: string,
    status: string,
  ) =>
    request<{ task: Task }>("/tasks", token, {
      title,
      description,
      priority,
      status,
    }),
  assign: (token: string, task_ids: string[], assigned_to: string) =>
    request<{ assigned_count: number }>("/tasks/assign", token, {
      task_ids,
      assigned_to,
    }),
};
