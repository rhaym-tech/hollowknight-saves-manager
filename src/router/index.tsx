import { useRoutes } from "react-router-dom"
import MainMenu from "./pages/MainMenu"
import Undefined from "./pages/Undefined"

export function Routes() {
    return useRoutes([
        {
            path: "/",
            element: <MainMenu />
        },
        {
            path: "/*",
            element: <Undefined />
        }
    ]);
}