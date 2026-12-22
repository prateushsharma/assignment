"""Black-box integration tests for the task management API."""

import json
import os
import unittest
import urllib.error
import urllib.request
import uuid


BASE = os.environ["TEST_API_URL"]


class WorkflowTests(unittest.TestCase):
    def request(self, path, data=None, token=None, expected=200, method=None):
        headers = {"Content-Type": "application/json"}

        if token:
            headers["Authorization"] = f"Bearer {token}"

        body = json.dumps(data).encode() if data is not None else None

        request = urllib.request.Request(
            BASE + path,
            data=body, method=method,
            headers=headers,
        )

        try:
            with urllib.request.urlopen(
                request, timeout=20
            ) as response:
                status = response.status
                result = json.loads(response.read())
        except urllib.error.HTTPError as error:
            status = error.code
            result = json.loads(error.read())

        self.assertEqual(
            status,
            expected,
            f"{path}: {status} {result}",
        )

        return result

    def login(self, email, password):
        challenge = self.request("/auth/login", {
            "email": email,
            "password": password,
        })

        self.assertIn("login_challenge_id", challenge)
        self.assertNotIn("access_token", challenge)
        self.assertNotIn("token", challenge)
        self.assertNotIn("code", challenge)

        mail = self.request("/dev/email-logs/latest")

        self.assertEqual(mail["recipient"], email)
        self.assertEqual(
            mail["login_challenge_id"],
            challenge["login_challenge_id"],
        )

        self.assertRegex(mail["code"], r"^[0-9]{6}$")

        payload = {
            "login_challenge_id": challenge["login_challenge_id"],
            "code": mail["code"],
        }

        incorrect = (
            "000000" if mail["code"] != "000000"
            else "111111"
        )

        self.request(
            "/auth/verify-2fa",
            {**payload, "code": incorrect},
            expected=401,
        )

        verified = self.request(
            "/auth/verify-2fa",
            payload,
        )

        self.request(
            "/auth/verify-2fa",
            payload,
            expected=401,
        )

        token = verified["access_token"]

        self.assertTrue(token)

        identity = self.request(
            "/auth/me",
            token=token,
        )

        self.assertEqual(
            identity["user"]["email"],
            email,
        )

        self.assertNotIn(
            "password_hash",
            identity["user"],
        )

        return token, verified["user"]

    def test_assignment_workflow(self):
        seed = self.request("/seed/users", {})
        self.assertEqual(seed["created"], 2)

        repeat = self.request("/seed/users", {})
        self.assertEqual(repeat["created"], 0)

        self.request(
            "/auth/login",
            {
                "email": "admin@example.com",
                "password": "wrong-password",
            },
            expected=401,
        )

        self.request("/auth/me", expected=401)

        self.request(
            "/auth/me",
            token="invalid-token",
            expected=401,
        )

        admin, admin_user = self.login(
            "admin@example.com",
            "Admin@12345",
        )

        self.assertEqual(admin_user["role"], "ADMIN")

        staff = self.request("/users/staff", token=admin)

        self.assertEqual(staff["total"], 1)

        james_id = staff["staff"][0]["id"]

        self.request(
            "/tasks",
            {"title": "   "},
            admin,
            400,
        )

        task_ids = []

        for index in range(1, 6):
            created = self.request(
                "/tasks",
                {
                    "title": f"Task {index}",
                    "priority": ["high","medium","low","medium","low"][index-1],
                    "description": f"Description {index}",
                },
                admin,
                201,
            )

            task_ids.append(created["task"]["id"])

        self.assertEqual(len(set(task_ids)), 5)

        self.request(
            "/tasks/assign",
            {
                "task_ids": [task_ids[0], task_ids[0]],
                "assigned_to": james_id,
            },
            admin,
            400,
        )

        self.request(
            "/tasks/assign",
            {
                "task_ids": [
                    task_ids[0],
                    str(uuid.uuid4()),
                ],
                "assigned_to": james_id,
            },
            admin,
            404,
        )

        unchanged = self.request("/tasks", token=admin)

        self.assertTrue(all(
            task["assigned_to"] is None
            for task in unchanged["tasks"]
        ))

        assigned = self.request(
            "/tasks/assign",
            {
                "task_ids": task_ids[:3],
                "assigned_to": james_id,
            },
            admin,
        )

        self.assertEqual(assigned["assigned_count"], 3)

        james, staff_user = self.login(
            "jamesbond@example.com",
            "James@12345",
        )

        self.assertEqual(staff_user["role"], "STAFF")
        self.assertEqual(staff_user["id"], james_id)

        denied = self.request(
            "/tasks",
            {"title": "Unauthorized task"},
            james,
            403,
        )

        self.assertEqual(
            denied["error"]["code"],
            "FORBIDDEN",
        )

        self.request(
            "/tasks/assign",
            {
                "task_ids": task_ids[:1],
                "assigned_to": james_id,
            },
            james,
            403,
        )

        self.request("/tasks", token=james, expected=403)

        self.request(
            "/users/staff",
            token=james,
            expected=403,
        )

        first = self.request(
            "/tasks/view-my-tasks",
            token=james,
        )

        self.assertEqual(first["summary"]["total_assigned_tasks"], 3)
        self.assertFalse(first["cache"]["hit"])

        self.assertEqual(
            {task["id"] for task in first["tasks"]},
            set(task_ids[:3]),
        )

        second = self.request(
            "/tasks/view-my-tasks",
            token=james,
        )

        self.assertTrue(second["cache"]["hit"])
        self.assertEqual(first, {
            "user": {"email": "jamesbond@example.com", "role": "staff"},
            "summary": {"total_assigned_tasks": 3},
            "cache": {"hit": False},
            "tasks": [
                {"id": task_ids[i], "title": f"Task {i+1}", "status": "todo",
                 "priority": priority, "assigned_to": "jamesbond@example.com"}
                for i, priority in enumerate(["high", "medium", "low"])
            ],
        })
        self.assertEqual(second, {**first, "cache": {"hit": True}})
        path = "/tasks/" + task_ids[0]
        self.request(path, {"status": "done"}, james, 403, method="PATCH")
        self.request(path, {"priority": "urgent"}, admin, 400, method="PATCH")
        self.request(path, {"status": "done"}, admin, method="PATCH")
        updated = self.request("/tasks/view-my-tasks", token=james)
        self.assertFalse(updated["cache"]["hit"])
        self.assertEqual(updated["tasks"][0]["status"], "done")
        self.assertTrue(self.request("/tasks/view-my-tasks", token=james)["cache"]["hit"])
        self.assertEqual(second["tasks"], first["tasks"])

        admin_tasks = self.request(
            "/tasks/view-my-tasks",
            token=admin,
        )

        self.assertEqual(admin_tasks["summary"]["total_assigned_tasks"], 0)

        self.request(
            "/tasks/assign",
            {
                "task_ids": [task_ids[3]],
                "assigned_to": james_id,
            },
            admin,
        )

        refreshed = self.request(
            "/tasks/view-my-tasks",
            token=james,
        )

        self.assertEqual(refreshed["summary"]["total_assigned_tasks"], 4)
        self.assertFalse(refreshed["cache"]["hit"])

        cached = self.request(
            "/tasks/view-my-tasks",
            token=james,
        )

        self.assertTrue(cached["cache"]["hit"])
        self.assertEqual(cached["summary"]["total_assigned_tasks"], 4)

        all_tasks = self.request("/tasks", token=admin)

        self.assertEqual(all_tasks["total"], 5)

        self.request(
            "/tasks/view-my-tasks",
            expected=401,
        )

    def test_api_documentation(self):
        spec = self.request("/openapi.json")

        self.assertEqual(spec["openapi"], "3.0.3")

        required = {
            "/seed/users",
            "/auth/login",
            "/auth/verify-2fa",
            "/dev/email-logs/latest",
            "/tasks",
            "/tasks/assign",
            "/tasks/view-my-tasks",
        }

        self.assertTrue(required.issubset(spec["paths"]))

        with urllib.request.urlopen(
            BASE + "/swagger-ui", timeout=10
        ) as response:
            self.assertEqual(response.status, 200)
            self.assertIn(
                b"SwaggerUIBundle",
                response.read(),
            )

    def test_cors(self):
        for origin in [
            "http://localhost:5173",
            "http://127.0.0.1:5173",
        ]:
            request = urllib.request.Request(
                BASE + "/tasks",
                method="OPTIONS",
                headers={
                    "Origin": origin,
                    "Access-Control-Request-Method": "POST",
                    "Access-Control-Request-Headers":
                        "authorization,content-type",
                },
            )

            with urllib.request.urlopen(
                request, timeout=10
            ) as response:
                self.assertEqual(
                    response.headers.get(
                        "Access-Control-Allow-Origin"
                    ),
                    origin,
                )

        unknown = urllib.request.Request(
            BASE + "/health",
            headers={"Origin": "https://untrusted.example"},
        )

        with urllib.request.urlopen(
            unknown, timeout=10
        ) as response:
            self.assertIsNone(
                response.headers.get(
                    "Access-Control-Allow-Origin"
                )
            )

    def test_health(self):
        health = self.request("/health")
        ready = self.request("/ready")

        self.assertEqual(health["status"], "ok")
        self.assertTrue(ready["postgres"])
        self.assertTrue(ready["redis"])


if __name__ == "__main__":
    unittest.main(verbosity=2)
