import { useEffect, useState } from "react";
import {
  LogOut,
  RefreshCw,
  Plus,
  Inbox,
  UserRound,
  Send,
  Database,
} from "lucide-react";
import {
  api,
  ApiError,
  type Session,
  type Task,
  type Staff,
  type CacheInfo,
} from "./api";
import { Brand } from "./Brand";

export function Workspace({
  session,
  logout,
}: {
  session: Session;
  logout: (message?: string) => void;
}) {
  const { access_token: token, user } = session,
    admin = user.role === "ADMIN";
  const [tasks, setTasks] = useState<Task[]>([]),
    [staff, setStaff] = useState<Staff[]>([]),
    [cache, setCache] = useState<CacheInfo>();
  const [selected, select] = useState<string[]>([]),
    [target, setTarget] = useState("");
  const [busy, setBusy] = useState(true),
    [error, setError] = useState(""),
    [info, setInfo] = useState("");
  const [priority, setPriority] = useState("medium");
  const [status, setStatus] = useState("todo");
  const [title, setTitle] = useState(""),
    [description, setDescription] = useState("");
  async function load() {
    if (admin) {
      const [list, people] = await Promise.all([
        api.all(token),
        api.staff(token),
      ]);
      setTasks(list.tasks);
      setStaff(people.staff);
      setTarget((old) =>
        people.staff.some((p) => p.id === old)
          ? old
          : people.staff[0]?.id || "",
      );
      select((ids) => ids.filter((id) => list.tasks.some((t) => t.id === id)));
    } else {
      const r = await api.mine(token);
      setCache(r.cache);
      setTasks(r.tasks);
    }
  }
  async function run(action: () => Promise<void>) {
    setBusy(true);
    setInfo("");
    setError("");
    try {
      await action();
    } catch (e) {
      if (e instanceof ApiError && e.status === 401) {
        logout("Session expired. Please sign in again.");
        return;
      }
      setError(
        e instanceof ApiError && e.status === 403
          ? "403 Forbidden — Only admins can create or assign tasks."
          : (e as Error).message,
      );
    } finally {
      setBusy(false);
    }
  }
  useEffect(() => {
    void run(load);
  }, []);
  const count = tasks.filter((t) => t.assigned_to).length;
  return (
    <>
      <header>
        <nav>
          <Brand />
          <div className="identity">
            <i>{user.name[0]}</i>
            <div>
              {user.name}
              <small>{user.role}</small>
            </div>
            <button className="secondary" onClick={() => logout()}>
              <LogOut />
              Sign out
            </button>
          </div>
        </nav>
      </header>
      <main className="page">
        <div className="heading">
          <div>
            <small>{admin ? "TEAM WORKSPACE" : "PERSONAL WORKSPACE"}</small>
            <h2>
              {admin ? "All tasks" : "My tasks"} <em>{tasks.length}</em>
            </h2>
          </div>
          <button
            disabled={busy}
            className="secondary"
            onClick={() => run(load)}
          >
            <RefreshCw />
            {busy ? "Loading…" : "Refresh"}
          </button>
        </div>
        {error && <aside role="alert">{error}</aside>}
        {info && <aside role="status">{info}</aside>}
        <div className="grid">
          <section className="panel list">
            {admin ? (
              <>
                <div className="summary">
                  {count} assigned <span>·</span> {tasks.length - count}{" "}
                  unassigned
                </div>
                <div className="assign">
                  <strong>{selected.length} selected</strong>
                  <select
                    aria-label="Assign to"
                    value={target}
                    disabled={busy}
                    onChange={(e) => setTarget(e.target.value)}
                  >
                    {!staff.length && (
                      <option value="">No staff available</option>
                    )}
                    {staff.map((p) => (
                      <option key={p.id} value={p.id}>
                        {p.name}
                      </option>
                    ))}
                  </select>
                  <button
                    disabled={busy || !selected.length || !target}
                    onClick={() =>
                      run(async () => {
                        const result = await api.assign(
                          token,
                          selected,
                          target,
                        );
                        select([]);
                        setInfo(
                          "Assigned " +
                            result.assigned_count +
                            " to " +
                            staff.find((p) => p.id === target)?.name +
                            ".",
                        );
                        await load();
                      })
                    }
                  >
                    <Send />
                    Assign
                  </button>
                </div>
              </>
            ) : (
              <div className="summary">
                <Database />
                {cache
                  ? (cache.hit ? "redis" : "database") +
                    " · cache.hit = " +
                    cache.hit
                  : "Assigned to you"}
              </div>
            )}
            {!tasks.length ? (
              <div className="empty">
                <Inbox size={36} />
                <h3>
                  {busy
                    ? "Loading…"
                    : error
                      ? "No tasks to display"
                      : admin
                        ? "No tasks yet"
                        : "No assignments yet"}
                </h3>
                <p>
                  {!busy &&
                    !error &&
                    (admin
                      ? "Create your first task to get started."
                      : "New assignments will appear here.")}
                </p>
              </div>
            ) : (
              tasks.map((t) => (
                <label className="row" key={t.id}>
                  {admin && (
                    <input
                      disabled={busy}
                      type="checkbox"
                      aria-label={"Select " + t.title}
                      checked={selected.includes(t.id)}
                      onChange={(e) =>
                        select(
                          e.target.checked
                            ? [...selected, t.id]
                            : selected.filter((x) => x !== t.id),
                        )
                      }
                    />
                  )}
                  <div>
                    <strong>{t.title}</strong>
                    {t.description && <p>{t.description}</p>}
                    <p>
                      {t.priority} priority · {t.status.replace("_", " ")}
                    </p>
                    {t.created_at && (
                      <time>
                        {new Date(t.created_at).toLocaleDateString(undefined, {
                          day: "numeric",
                          month: "short",
                          year: "numeric",
                        })}
                      </time>
                    )}
                  </div>
                  <span className={t.assigned_to ? "badge" : "badge muted"}>
                    {t.assigned_to ? (
                      <>
                        <UserRound />
                        {admin
                          ? staff.find((p) => p.id === t.assigned_to)?.name ||
                            "Assigned"
                          : user.name}
                      </>
                    ) : (
                      "Unassigned"
                    )}
                  </span>
                </label>
              ))
            )}
          </section>
          <form
            className="panel create"
            onSubmit={(e) => {
              e.preventDefault();
              void run(async () => {
                await api.create(
                  token,
                  title.trim(),
                  description.trim(),
                  priority,
                  status,
                );
                setTitle("");
                setPriority("medium");
                setStatus("todo");
                setDescription("");
                setInfo("Task created.");
                await load();
              });
            }}
          >
            <h3>{admin ? "New task" : "Check permissions"}</h3>
            {!admin && (
              <p>
                Only admins can create tasks. Submit a title to check your
                access with the API.
              </p>
            )}
            <fieldset disabled={busy}>
              <label>
                Task title
                <input
                  placeholder="What needs doing?"
                  required
                  maxLength={255}
                  value={title}
                  onChange={(e) => setTitle(e.target.value)}
                />
              </label>
              {admin && (
                <label>
                  Description <time>Optional</time>
                  <textarea
                    placeholder="Add details…"
                    maxLength={5000}
                    rows={4}
                    value={description}
                    onChange={(e) => setDescription(e.target.value)}
                  />
                </label>
              )}
              {admin && (
                <>
                  <label>
                    Priority
                    <select
                      value={priority}
                      onChange={(e) => setPriority(e.target.value)}
                    >
                      <option value="high">High</option>
                      <option value="medium">Medium</option>
                      <option value="low">Low</option>
                    </select>
                  </label>
                  <label>
                    Status
                    <select
                      value={status}
                      onChange={(e) => setStatus(e.target.value)}
                    >
                      <option value="todo">To do</option>
                      <option value="in_progress">In progress</option>
                      <option value="done">Done</option>
                    </select>
                  </label>
                </>
              )}
              <button disabled={!title.trim()}>
                <Plus />
                {admin ? "Create task" : "Try creating a task"}
              </button>
            </fieldset>
            {!admin && error && <aside>{error}</aside>}
          </form>
        </div>
      </main>
    </>
  );
}
