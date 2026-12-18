from hello import greet


def test_default():
    assert greet() == "Hello, world!"


def test_name():
    assert greet("Serhiy") == "Hello, Serhiy!"


def test_shout():
    assert greet("dev", shout=True) == "HELLO, DEV!"
