/*
	SQL date predicates extracted from
	chrome/content/zotero/xpcom/utilities/date.js
	so Node can import them. The checks match those functions, including a
	truthy allowZeroes flag and substr offsets on the original value.
*/

const sqldateRE = /^\-?[0-9]{4}\-(0[1-9]|10|11|12)\-(0[1-9]|[1-2][0-9]|30|31)$/;
const sqldateWithZeroesRE = /^\-?[0-9]{4}\-(0[0-9]|10|11|12)\-(0[0-9]|[1-2][0-9]|30|31)$/;
const sqldatetimeRE = /^\-?[0-9]{4}\-(0[1-9]|10|11|12)\-(0[1-9]|[1-2][0-9]|30|31) ([0-1][0-9]|[2][0-3]):([0-5][0-9]):([0-5][0-9])$/;
const sqlDateTimeWithoutSecondsRE = /^\-?[0-9]{4}\-(0[1-9]|10|11|12)\-(0[1-9]|[1-2][0-9]|30|31) ([0-1][0-9]|[2][0-3]):([0-5][0-9])$/;

export function isSQLDate(str, allowZeroes) {
	if (allowZeroes) {
		return sqldateWithZeroesRE.test(str);
	}
	return sqldateRE.test(str);
}

export function isSQLDateTime(str) {
	return sqldatetimeRE.test(str);
}

export function isSQLDateTimeWithoutSeconds(str) {
	return sqlDateTimeWithoutSecondsRE.test(str);
}

export function sqlHasYear(sqldate) {
	return isSQLDate(sqldate, true) && sqldate.substr(0, 4) != '0000';
}

export function sqlHasMonth(sqldate) {
	return isSQLDate(sqldate, true) && sqldate.substr(5, 2) != '00';
}

export function sqlHasDay(sqldate) {
	return isSQLDate(sqldate, true) && sqldate.substr(8, 2) != '00';
}
