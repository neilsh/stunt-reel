"""The one `Fixes`/`Closes`/`Part of #N` pattern `pr_lint` and `merge_bar` share (#983)."""

from __future__ import annotations

from stunt_reel.pr_body import budget_waivers, issue_links, rewritten_links


def test_each_closing_keyword_links_its_issue() -> None:
    for keyword in ("Fixes", "Closes", "Part of"):
        assert [match.group(1) for match in issue_links(f"{keyword} #863")] == ["863"]


def test_a_body_may_name_several_issues() -> None:
    body = "Part of #12\n\nFixes #863"
    assert [match.group(0) for match in issue_links(body)] == ["Part of #12", "Fixes #863"]


def test_a_link_names_one_issue_not_its_prefix() -> None:
    assert [match.group(1) for match in issue_links("Fixes #8630")] == ["8630"]


def test_a_body_with_no_closing_keyword_links_nothing() -> None:
    assert issue_links("Adds the task. Resolves #5.") == []


# The bodies below are how PR #1510 and its siblings arrived after the cloud write path
# rewrote their image links.


def test_a_rewritten_image_link_is_found() -> None:
    body = "Capture: [INTRO 1013](`` https://github.com/o/r/blob/0730a82/i.png?raw=true) `` done"
    assert rewritten_links(body) == ["https://github.com/o/r/blob/0730a82/i.png?raw=true"]


def test_rewritten_reference_and_img_targets_are_found() -> None:
    body = '[p]: `` https://x.test/a.png ``\n<img src="` https://x.test/b.png" ` alt="b">'
    assert rewritten_links(body) == ["https://x.test/a.png", "https://x.test/b.png"]


def test_trailing_punctuation_swallowed_into_the_code_span_is_dropped() -> None:
    assert rewritten_links("[sheet](`` https://x.test/a.png): the sheet ``") == [
        "https://x.test/a.png"
    ]


def test_plain_links_images_and_code_link_text_are_not_rewritten() -> None:
    body = "![a](https://x.test/a.png) [`work/b.png`](https://x.test/b.png) `[c](d)`"
    assert rewritten_links(body) == []


def test_a_target_written_in_backticks_without_the_proxys_space_is_not_rewritten() -> None:
    assert rewritten_links('[note]: `https://x.test/a`\n<a href="`https://x.test/b`">') == []


def test_a_budget_waiver_names_its_figures() -> None:
    assert budget_waivers("Waived: budget triangles (the new trees are the point)") == {"triangles"}
    assert budget_waivers("x\nWaived: budget zip, triangles (both grow)\n") == {"zip", "triangles"}


def test_a_fenced_budget_waiver_waives_nothing() -> None:
    assert budget_waivers("```\nWaived: budget zip (example)\n```") == frozenset()


def test_a_budget_waiver_needs_a_reason() -> None:
    assert budget_waivers("Waived: budget zip") == frozenset()


def test_an_unknown_budget_figure_waives_nothing() -> None:
    assert budget_waivers("Waived: budget fit_ms (slow runner)") == frozenset()
