import json
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
from urllib.parse import urlparse, parse_qs

from .session import list_projects, list_sessions, get_session
from .search import search_sessions
from .ui import HTML_PAGE


class _Handler(BaseHTTPRequestHandler):
    projects_dir: Path = Path.home() / ".claude" / "projects"

    def log_message(self, fmt, *args):
        pass

    def _json(self, data, status: int = 200):
        body = json.dumps(data).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def _html(self, html: str):
        body = html.encode()
        self.send_response(200)
        self.send_header("Content-Type", "text/html; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        parsed = urlparse(self.path)
        path = parsed.path
        qs = parse_qs(parsed.query)

        if path == "/api/projects":
            self._json(list_projects(self.projects_dir))
            return

        if path.startswith("/api/projects/"):
            parts = path.split("/")
            # ['', 'api', 'projects', project_id, 'sessions', session_id?]
            if len(parts) >= 5 and parts[4] == "sessions":
                pid = parts[3]
                if len(parts) == 5:
                    self._json(list_sessions(self.projects_dir, pid))
                    return
                if len(parts) == 6:
                    detail = get_session(self.projects_dir, pid, parts[5])
                    if detail is None:
                        self._json({"error": "not found"}, 404)
                    else:
                        self._json(detail)
                    return

        if path == "/api/search":
            q_list = qs.get("q", [])
            if not q_list or not q_list[0]:
                self._json({"error": "missing q"}, 400)
                return
            q = q_list[0]
            project = (qs.get("project") or [None])[0]
            try:
                limit = min(int((qs.get("limit") or ["500"])[0]), 2000)
            except ValueError:
                limit = 500
            self._json(search_sessions(self.projects_dir, q, project, limit))
            return

        self._html(HTML_PAGE)


def run_server(projects_dir: Path, port: int):
    handler = type("Handler", (_Handler,), {"projects_dir": projects_dir})
    httpd = HTTPServer(("", port), handler)
    print(f"session-viz starting")
    print(f"  Projects dir: {projects_dir}")
    print(f"  Port:         {port}")
    print(f"  Open:         http://localhost:{port}")
    httpd.serve_forever()
