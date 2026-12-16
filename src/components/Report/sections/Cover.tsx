import { JSX, useContext } from "react";
import { parseISO } from "date-fns";
import PageContent from "../layout/PageContent";
import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { Gender, ReportUser } from "@/utils/backend/models";

type Props = {
    beginDate: number;
    endDate: number;
    user: ReportUser;
};

export default function Cover({
    beginDate,
    endDate,
    user,
}: Props): JSX.Element {
    const { translate, formatDate, formatNumber } =
        useContext(I18nSettingsContext);

    const begin = formatDate(beginDate);
    const end = formatDate(endDate);

    // Only what the user has given
    const userData: [string, string][] = [
        [translate("name"), user.name],
        ...(user.gender
            ? [
                  [
                      translate("gender"),
                      translate(
                          user.gender == Gender.Female
                              ? "gender_female"
                              : "gender_male",
                      ),
                  ] as [string, string],
              ]
            : []),
        ...(user.birthDate
            ? [
                  [
                      translate("birth_date"),
                      formatDate(parseISO(user.birthDate).getTime() / 1000),
                  ] as [string, string],
              ]
            : []),
        ...(user.height
            ? [
                  [
                      translate("height"),
                      `${formatNumber(user.height / 100, 2)} m`,
                  ] as [string, string],
              ]
            : []),
    ];

    return (
        <PageContent>
            <div className="report-cover">
                <h1>{translate("progression_report")}</h1>
                <span>{begin + " - " + end}</span>
                <table className="report-user">
                    <tbody>
                        {userData.map(([label, value]) => (
                            <tr key={label}>
                                <td>{label}:</td>
                                <td>{value}</td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
        </PageContent>
    );
}
