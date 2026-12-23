import { useContext, useState } from "react";
import { Modal } from "@/components/Dialogs/Modal";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { NewActivityForm } from "@/utils/NewActivityUtils";
import { ActivitySourceStep } from "./ActivitySourceStep";
import { ActivityFormStep } from "./ActivityFormStep";
import "@/styles/Activities/NewActivityModal.css";

type Props = {
    onClose: () => void;
    onCreated: () => void;
};

/** Registers a strength activity by hand: first what it starts from, then its data and sets. */
export function NewActivityModal({ onClose, onCreated }: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const [form, setForm] = useState<NewActivityForm | null>(null);

    return (
        <Modal
            size={form ? "md" : "xs"}
            onClose={onClose}
            header={<span>{translate("register_activity")}</span>}
            body={
                form ? (
                    <ActivityFormStep
                        initial={form}
                        onSaved={() => {
                            onClose();
                            onCreated();
                        }}
                    />
                ) : (
                    <ActivitySourceStep onReady={setForm} />
                )
            }
        />
    );
}
