"""Tiny greeting CLI."""
import argparse


def greet(name: str = "world", shout: bool = False) -> str:
    message = f"Hello, {name}!"
    return message.upper() if shout else message


def main() -> None:
    parser = argparse.ArgumentParser(description="Print a greeting")
    parser.add_argument("name", nargs="?", default="world")
    parser.add_argument("--shout", action="store_true", help="uppercase output")
    args = parser.parse_args()
    print(greet(args.name, args.shout))


if __name__ == "__main__":
    main()
