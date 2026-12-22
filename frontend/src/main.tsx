import { Brand } from "./Brand";
import { createRoot } from "react-dom/client";
import { useState } from "react";
import { Login } from "./Login";
import { Workspace } from "./Workspace";
import type { Session } from "./api";
import "./style.css";

function App() {
  const [session, setSession] = useState<Session>();
  const [notice, setNotice] = useState("");
  return session ? (
    <Workspace
      session={session}
      logout={(message = "") => {
        setNotice(message);
        setSession(undefined);
      }}
    />
  ) : (
    <Login notice={notice} onLogin={setSession} />
  );
}
createRoot(document.getElementById("root")!).render(<App />);
