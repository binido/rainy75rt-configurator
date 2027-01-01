import { mount } from "svelte";
import App from "./App.svelte";
import { getLocale } from "./paraglide/runtime.js";
import "./app.css";

document.documentElement.lang = getLocale();
mount(App, { target: document.getElementById("app")! });
