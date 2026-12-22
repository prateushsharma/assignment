import { useState } from "react";
import {
  ArrowRight,
  Mail,
  KeyRound,
  Check,
  Inbox,
  ArrowLeft,
} from "lucide-react";
import { api, type Session } from "./api";
import { Brand } from "./Brand";

export function Login({
  onLogin,
  notice,
}: {
  onLogin: (s: Session) => void;
  notice: string;
}) {
  const [email, setEmail] = useState(""),
    [password, setPassword] = useState(""),
    [id, setId] = useState(""),
    [code, setCode] = useState("");
  const [busy, setBusy] = useState(false),
    [error, setError] = useState(notice),
    [info, setInfo] = useState("");
  async function run(fn: () => Promise<void>) {
    setBusy(true);
    setError("");
    setInfo("");
    try {
      await fn();
    } catch (e) {
      setError((e as Error).message);
    } finally {
      setBusy(false);
    }
  }
  return (
    <main className="login">
      <section className="hero">
        <Brand />
        <div>
          <small>TEAM WORKSPACE</small>
          <h1>
            Every task
            <br />
            in its place<span>.</span>
          </h1>
          <p>Create, assign and follow your team's work.</p>
        </div>
        <div className="art" aria-hidden="true">
          <div className="paper">
            {[0, 1, 2].map((i) => (
              <div key={i}>
                <i>{i !== 2 && <Check />}</i>
                <b />
              </div>
            ))}
          </div>
          <i className="stamp">
            <Check size={48} />
          </i>
        </div>
      </section>
      <section className="entry">
        <div>
          <div className="mobile">
            <Brand />
          </div>
          <i className="symbol">{id ? <Mail /> : <KeyRound />}</i>
          <h2>{id ? "Check your email" : "Welcome back"}</h2>
          <p>
            {id
              ? "Enter the six-digit code sent to " + email + "."
              : "Sign in to your workspace."}
          </p>
          <form
            onSubmit={(e) => {
              e.preventDefault();
              void run(async () => {
                if (id) {
                  onLogin(await api.verify(id, code));
                  return;
                }
                setId(
                  (await api.login(email.trim(), password)).login_challenge_id,
                );
                setPassword("");
              });
            }}
          >
            <fieldset disabled={busy}>
              {id ? (
                <label>
                  Verification code
                  <input
                    className="code"
                    required
                    inputMode="numeric"
                    autoComplete="one-time-code"
                    pattern="[0-9]{6}"
                    maxLength={6}
                    value={code}
                    onChange={(e) => setCode(e.target.value.replace(/\D/g, ""))}
                  />
                </label>
              ) : (
                <>
                  <label>
                    Email address
                    <input
                      required
                      type="email"
                      autoComplete="username"
                      placeholder="you@company.com"
                      value={email}
                      onChange={(e) => setEmail(e.target.value)}
                    />
                  </label>
                  <label>
                    Password
                    <input
                      required
                      type="password"
                      autoComplete="current-password"
                      placeholder="Enter your password"
                      value={password}
                      onChange={(e) => setPassword(e.target.value)}
                    />
                  </label>
                </>
              )}
              {error && <aside role="alert">{error}</aside>}
              {info && <aside role="status">{info}</aside>}
              <button>
                {busy ? "Please wait…" : id ? "Verify and sign in" : "Continue"}
                <ArrowRight />
              </button>
              {id && (
                <button
                  type="button"
                  className="link"
                  onClick={() => {
                    setId("");
                    setCode("");
                    setError("");
                    setInfo("");
                  }}
                >
                  <ArrowLeft />
                  Back to sign in
                </button>
              )}
            </fieldset>
          </form>
          {import.meta.env.DEV && (
            <div className="dev">
              <small>LOCAL DEVELOPMENT</small>
              <button
                disabled={busy}
                className="secondary"
                onClick={() =>
                  run(async () => {
                    if (!id) {
                      const r = await api.seed();
                      setInfo(
                        r.created
                          ? r.created + " accounts created."
                          : "Accounts already initialized.",
                      );
                      return;
                    }
                    const mail = await api.mail();
                    if (mail.login_challenge_id !== id)
                      throw new Error(
                        "The latest email belongs to another login. Start again.",
                      );
                    setCode(mail.code);
                    setInfo("Code loaded from the development email log.");
                  })
                }
              >
                <Inbox />
                {id ? "Load code from email log" : "Initialize demo accounts"}
              </button>
            </div>
          )}
        </div>
      </section>
    </main>
  );
}
