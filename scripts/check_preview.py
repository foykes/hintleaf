"""Run after python3 scripts/preview.py with Playwright and its Chromium browser installed."""

from pathlib import Path
import os
from playwright.sync_api import sync_playwright

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM_PATH"))
    p = browser.new_page(viewport={"width": 1360, "height": 865}, device_scale_factor=1)
    errors = []
    p.on("pageerror", lambda e: errors.append(str(e)))
    p.goto((Path(__file__).resolve().parents[1] / "dist/Hintleaf.html").as_uri())
    assert p.input_value("#app") == "vscode"
    for app, key, title in [
        ("vscode", "Cmd+K Z", "Режим Zen"),
        ("telegram", "Cmd+K", "Быстрый поиск"),
        ("figma", "Shift+1", "Показать весь макет"),
        ("codex", "Cmd+J", "Нижняя панель"),
    ]:
        p.select_option("#app", app)
        assert p.locator(".row").count() == 12
        p.fill("#search", key)
        assert title in p.inner_text("#grid")
    p.select_option("#app", "photoshop")
    assert p.locator(".row").count() == 24 and p.locator("#hold").is_enabled()
    p.fill("#search", "⌘J")
    assert p.locator(".row").count() == 1 and "через копирование" in p.inner_text(
        ".row"
    )
    p.keyboard.press("Escape")
    assert p.locator(".row").count() == 24
    p.keyboard.press("Escape")
    assert p.is_hidden("#sheet")
    p.hover("#hold")
    p.mouse.down()
    p.wait_for_timeout(80)
    p.mouse.up()
    p.wait_for_timeout(840)
    assert p.is_hidden("#sheet")
    p.mouse.down()
    p.wait_for_timeout(500)
    assert p.is_hidden("#sheet")
    p.wait_for_timeout(405)
    assert p.is_visible("#sheet") and p.is_hidden("#field")
    p.mouse.up()
    assert p.is_hidden("#sheet")
    p.mouse.down()
    p.keyboard.press("c")
    p.wait_for_timeout(910)
    assert p.is_hidden("#sheet") and "отменён" in p.inner_text("#message")
    p.mouse.up()
    p.focus("#hold")
    p.keyboard.down("Space")
    p.wait_for_timeout(900)
    assert p.is_visible("#sheet")
    p.keyboard.up("Space")
    assert p.is_hidden("#sheet")
    p.click("#open")
    p.select_option("#os", "windows")
    p.click("#theme")
    for width in [360, 414, 768, 1024, 1280, 1600]:
        p.set_viewport_size({"width": width, "height": 850})
        for platform in ["mac", "windows", "linux"]:
            p.select_option("#os", platform)
            for option in p.locator("#app option").all():
                p.select_option("#app", option.get_attribute("value"))
                assert p.locator(".row").count() >= 12
                assert p.evaluate(
                    "document.documentElement.scrollWidth <= window.innerWidth"
                )
                assert p.evaluate(
                    '[...document.querySelectorAll(".row")].every(e=>e.scrollWidth<=e.clientWidth+1)'
                )
    p.select_option("#app", "vscode")
    p.fill("#search", "неизвестно")
    assert p.is_visible("#reset")
    p.click("#reset")
    assert p.locator(".row").count() == 12
    assert not errors, errors
    print(
        "Profiles, 6 widths, 2 themes, Esc, early exit, pointer hold, Space, suppression, search OK"
    )
