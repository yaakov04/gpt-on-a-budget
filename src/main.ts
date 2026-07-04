import {createApp} from "vue";
import {createPinia} from 'pinia';
import "./styles.css";
//import App from "./App.vue";
import App from "./AppChida.vue";

const app = createApp(App);
const pinia = createPinia();

app.use(pinia);
app.mount("#app");
