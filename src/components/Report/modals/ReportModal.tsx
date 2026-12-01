import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { useContext, useState } from "react";
import {
    Box,
    Button,
    Dialog,
    DialogContent,
    DialogTitle,
    IconButton,
    MenuItem,
    TextField,
} from "@mui/material";
import CloseIcon from "@mui/icons-material/Close";
import { DatePicker } from "@mui/x-date-pickers";
import { BackendClient } from "@/utils/backend/client";
import { useLoadingTask } from "@/hooks/useLoadingTask";
import { closeUnlessBackdrop } from "@/utils/DialogUtils";

type Props = {
    onClose: () => void;
};

/// Preset ranges, in months back from today (included), or a custom one picked by date.
type Period = 3 | 6 | "custom";

function startOfToday() {
    const date = new Date();
    date.setHours(0, 0, 0, 0);
    return date;
}

function monthsBefore(date: Date, months: number) {
    const result = new Date(date);
    result.setMonth(result.getMonth() - months);
    return result;
}

export function ReportModal({ onClose }: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const loadingTask = useLoadingTask();

    const [today] = useState(startOfToday);
    const [period, setPeriod] = useState<Period>(3);
    const [customFrom, setCustomFrom] = useState(() => monthsBefore(today, 3));
    const [customTo, setCustomTo] = useState(today);

    const from = period == "custom" ? customFrom : monthsBefore(today, period);
    const to = period == "custom" ? customTo : today;

    const generateReport = () => {
        loadingTask(
            BackendClient.loadReport(
                from.getTime() / 1000,
                to.getTime() / 1000 + 24 * 60 * 60 - 1,
            ).finally(onClose),
        );
    };

    return (
        <Dialog open={true} onClose={closeUnlessBackdrop(onClose)}>
            <DialogTitle>
                {translate("generate_report")}
                <IconButton onClick={onClose} className="modal-close-button">
                    <CloseIcon />
                </IconButton>
            </DialogTitle>

            <DialogContent dividers>
                <Box
                    sx={{
                        display: "flex",
                        flexDirection: "column",
                        gap: 2,
                        pt: 1,
                    }}
                >
                    <TextField
                        select
                        size="small"
                        fullWidth
                        label={translate("period")}
                        value={period}
                        onChange={(e) => setPeriod(e.target.value as Period)}
                    >
                        <MenuItem value={3}>
                            {translate("last_3_months")}
                        </MenuItem>
                        <MenuItem value={6}>
                            {translate("last_6_months")}
                        </MenuItem>
                        <MenuItem value="custom">
                            {translate("custom_range")}
                        </MenuItem>
                    </TextField>
                    {period == "custom" && (
                        <>
                            <DatePicker
                                label={translate("begin_date")}
                                value={from}
                                maxDate={
                                    today.getTime() > to.getTime() ? to : today
                                }
                                onChange={(value) => {
                                    if (value != null) {
                                        setCustomFrom(value);
                                    }
                                }}
                                slotProps={{
                                    textField: {
                                        size: "small",
                                        fullWidth: true,
                                    },
                                }}
                            />
                            <DatePicker
                                label={translate("end_date")}
                                value={to}
                                minDate={from}
                                maxDate={today}
                                onChange={(value) => {
                                    if (value != null) {
                                        setCustomTo(value);
                                    }
                                }}
                                slotProps={{
                                    textField: {
                                        size: "small",
                                        fullWidth: true,
                                    },
                                }}
                            />
                        </>
                    )}
                    <Button variant="contained" onClick={generateReport}>
                        {translate("generate")}
                    </Button>
                </Box>
            </DialogContent>
        </Dialog>
    );
}
