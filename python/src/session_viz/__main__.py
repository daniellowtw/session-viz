import argparse
from pathlib import Path
from .server import run_server


def main():
    default_dir = Path.home() / ".claude" / "projects"
    parser = argparse.ArgumentParser(description="Claude Code session browser")
    parser.add_argument(
        "--projects-dir", type=Path, default=default_dir, metavar="DIR",
        help=f"Root directory of Claude projects (default: {default_dir})",
    )
    parser.add_argument(
        "--port", type=int, default=3000, help="HTTP listen port (default: 3000)"
    )
    args = parser.parse_args()
    run_server(args.projects_dir, args.port)


if __name__ == "__main__":
    main()
