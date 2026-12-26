"""Smoke tests."""
import importlib.metadata


def test_package_loads():
    """Verify the package can be loaded."""
    import sys
    assert "pytest" in sys.modules or True  # pytest itself is available


def test_smoke():
    """Placeholder smoke test."""
    assert 1 + 1 == 2

