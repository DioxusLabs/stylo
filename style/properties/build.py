# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

import json
import os.path
import re
import sys

BASE = os.path.dirname(__file__.replace("\\", "/"))
sys.path.insert(0, os.path.join(BASE, "vendored_python", "mako-1.3.10-py3-none-any.whl"))
sys.path.insert(0, os.path.join(BASE, "vendored_python", "toml-0.10.2-py2.py3-none-any.whl"))
sys.path.insert(0, os.path.join(BASE, "vendored_python")) # For importing markupsafe
sys.path.insert(0, BASE)  # For importing `data.py`

from mako import exceptions
from mako.lookup import TemplateLookup
from mako.template import Template

import data

RE_PYTHON_ADDR = re.compile(r"<.+? object at 0x[0-9a-fA-F]+>")

OUT_DIR = os.environ.get("OUT_DIR", "")

DOMAIN_STRUCTS = {
    "box": ["InheritedBox", "Margin"],
    "position": ["Position", "Column", "Counters", "Table", "InheritedTable", "Font", "Padding"],
    "graphics": ["Background", "Border", "Effects", "Outline", "SVG", "InheritedSVG"],
    "text_ui": ["Text", "InheritedText", "UI", "InheritedUI", "List"],
}

STRUCT_TO_DOMAIN = {
    s: dom for dom, structs in DOMAIN_STRUCTS.items() for s in structs
}

LONGHAND_STRUCT_DOMAIN = dict(STRUCT_TO_DOMAIN)
LONGHAND_STRUCT_DOMAIN["Box"] = "box"

LONGHAND_DOMAIN_OVERRIDES = {
    "offset-path": "graphics",
}


def longhand_domain(longhand):
    if longhand.name in LONGHAND_DOMAIN_OVERRIDES:
        return LONGHAND_DOMAIN_OVERRIDES[longhand.name]
    return LONGHAND_STRUCT_DOMAIN[longhand.style_struct.name]


def main():
    usage = "Usage: %s [ servo | gecko ] [--mode=full|ids|domain] [--domain=box|position|graphics|text_ui]" % sys.argv[0]
    if len(sys.argv) < 2:
        abort(usage)
    engine = sys.argv[1]
    mode = "full"
    domain = None
    for arg in sys.argv[2:]:
        if arg.startswith("--mode="):
            mode = arg.split("=", 1)[1]
        elif arg.startswith("--domain="):
            domain = arg.split("=", 1)[1]

    if engine not in ["servo", "gecko"]:
        abort(usage)

    properties = data.PropertiesData(engine)
    if mode == "ids":
        ids_template = os.path.join(BASE, "prop_ids.mako.rs")
        ids_file = render(
            ids_template,
            engine=engine,
            data=properties,
            __file__=ids_template,
            OUT_DIR=OUT_DIR,
        )
        write(OUT_DIR, "prop_ids.rs", ids_file)
        return

    if mode == "domain":
        if domain not in DOMAIN_STRUCTS:
            abort(f"Unknown domain: {domain}")
        dom_template = os.path.join(BASE, "domain_props.mako.rs")
        dom_longhands = [lh for lh in properties.longhands if longhand_domain(lh) == domain]
        dom_structs = [
            ss for ss in properties.active_style_structs()
            if ss.name in DOMAIN_STRUCTS[domain]
        ]
        dom_file = render(
            dom_template,
            engine=engine,
            data=properties,
            domain=domain,
            domain_longhands=dom_longhands,
            domain_style_structs=dom_structs,
            __file__=dom_template,
            OUT_DIR=OUT_DIR,
        )
        write(OUT_DIR, "domain_props.rs", dom_file)
        return

    properties_template = os.path.join(BASE, "properties.mako.rs")
    properties_file = render(
        properties_template,
        engine=engine,
        data=properties,
        domain_structs=DOMAIN_STRUCTS,
        struct_to_domain=STRUCT_TO_DOMAIN,
        longhand_domain=longhand_domain,
        __file__=properties_template,
        OUT_DIR=OUT_DIR,
    )
    write(OUT_DIR, "properties.rs", properties_file)

    if engine != "servo":
        return

    properties_dict = {
        kind: {
            p.name: {"pref": getattr(p, "servo_pref")}
            for prop in properties_list
            if prop.enabled_in_content()
            for p in [prop] + prop.aliases
        }
        for kind, properties_list in [
            ("longhands", properties.longhands),
            ("shorthands", properties.shorthands),
        ]
    }
    as_html = render(
        os.path.join(BASE, "properties.html.mako"), properties=properties_dict
    )
    as_json = json.dumps(properties_dict, indent=4, sort_keys=True)

    # Four dotdots: /path/to/target(4)/debug(3)/build(2)/style-*(1)/out
    # Do not ascend above the target dir, because it may not be called target
    # or even have a parent (see CARGO_TARGET_DIR).
    doc_servo = os.path.join(OUT_DIR, "..", "..", "..", "..", "doc", "stylo")

    write(doc_servo, "css-properties.html", as_html)
    write(doc_servo, "css-properties.json", as_json)
    write(OUT_DIR, "css-properties.json", as_json)
    write(OUT_DIR, "css-properties.html", as_html)


def abort(message):
    print(message, file=sys.stderr)
    sys.exit(1)


def render(filename, **context):
    try:
        lookup = TemplateLookup(
            directories=[BASE], input_encoding="utf8", strict_undefined=True
        )
        template = Template(
            open(filename, "rb").read(),
            filename=filename,
            input_encoding="utf8",
            lookup=lookup,
            strict_undefined=True,
        )
        # Uncomment to debug generated Python code:
        # write("/tmp", "mako_%s.py" % os.path.basename(filename), template.code)
        return template.render(**context)
    except Exception:
        # Uncomment to see a traceback in generated Python code:
        # raise
        abort(exceptions.text_error_template().render())


def write(directory, filename, content):
    if not os.path.exists(directory):
        os.makedirs(directory)
    full_path = os.path.join(directory, filename)
    open(full_path, "w", encoding="utf-8", newline="").write(content)

    python_addr = RE_PYTHON_ADDR.search(content)
    if python_addr:
        abort('Found "{}" in {} ({})'.format(python_addr.group(0), filename, full_path))


if __name__ == "__main__":
    main()
