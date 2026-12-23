import tomllib

def read_version() -> str:
    with open("../../Cargo.toml","rb") as file:
        manifest = tomllib.load(file)
        return manifest["workspace"]["package"]["version"]

copyright = 'This page is licensed under a CC-BY-SA 4.0 International License'
author = 'Wakunguma Kalimukwa'
release = read_version()
project = 'Mukwa User Manual'
version = release
language = 'en'

extensions = ['sphinx_simplepdf']

templates_path = ['_templates']
exclude_patterns = ['_build', 'Thumbs.db', '.DS_Store','.venv']

html_theme = 'furo'
html_title = f'Mukwa {version} Manual'
html_static_path = ['_static']
