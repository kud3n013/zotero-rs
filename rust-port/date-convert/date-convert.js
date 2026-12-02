/*
	SQL and ISO date conversions extracted from
	chrome/content/zotero/xpcom/utilities/date.js.
	Zotero.debug is not called. Failures still return false or ''.
*/

import {
	isSQLDate,
	isSQLDateTime,
	isSQLDateTimeWithoutSeconds,
} from '../date-sql/date-sql.js';

function lpad(string, pad, length) {
	string = string ? string + '' : '';
	while (string.length < length) {
		string = pad + string;
	}
	return string;
}

export function sqlToDate(sqldate, isUTC) {
	try {
		if (!isSQLDate(sqldate)
			&& !isSQLDateTime(sqldate)
			&& !isSQLDateTimeWithoutSeconds(sqldate)) {
			return false;
		}
		var datetime = sqldate.split(' ');
		var dateparts = datetime[0].split('-');
		if (datetime[1]) {
			var timeparts = datetime[1].split(':');
		}
		else {
			timeparts = [false, false, false];
		}
		if (dateparts.length == 1) {
			return false;
		}
		if (timeparts.length == 2) {
			timeparts[2] = '00';
		}
		if (isUTC) {
			return new Date(Date.UTC(dateparts[0], dateparts[1] - 1, dateparts[2],
				timeparts[0], timeparts[1], timeparts[2]));
		}
		return new Date(dateparts[0], dateparts[1] - 1, dateparts[2],
			timeparts[0], timeparts[1], timeparts[2]);
	}
	catch (e) {
		return false;
	}
}

export function dateToSQL(date, toUTC) {
	try {
		var year, month, day, hours, minutes, seconds;
		if (toUTC) {
			year = date.getUTCFullYear();
			month = date.getUTCMonth();
			day = date.getUTCDate();
			hours = date.getUTCHours();
			minutes = date.getUTCMinutes();
			seconds = date.getUTCSeconds();
		}
		else {
			year = date.getFullYear();
			month = date.getMonth();
			day = date.getDate();
			hours = date.getHours();
			minutes = date.getMinutes();
			seconds = date.getSeconds();
		}
		year = lpad(year, '0', 4);
		month = lpad(month + 1, '0', 2);
		day = lpad(day, '0', 2);
		hours = lpad(hours, '0', 2);
		minutes = lpad(minutes, '0', 2);
		seconds = lpad(seconds, '0', 2);
		return year + '-' + month + '-' + day + ' '
			+ hours + ':' + minutes + ':' + seconds;
	}
	catch (e) {
		return '';
	}
}

export function dateToISO(date) {
	var year = date.getUTCFullYear();
	var month = date.getUTCMonth();
	var day = date.getUTCDate();
	var hours = date.getUTCHours();
	var minutes = date.getUTCMinutes();
	var seconds = date.getUTCSeconds();
	year = lpad(year, '0', 4);
	month = lpad(month + 1, '0', 2);
	day = lpad(day, '0', 2);
	hours = lpad(hours, '0', 2);
	minutes = lpad(minutes, '0', 2);
	seconds = lpad(seconds, '0', 2);
	return year + '-' + month + '-' + day + 'T'
		+ hours + ':' + minutes + ':' + seconds + 'Z';
}

var re8601 = /^([0-9]{4})(-([0-9]{2})(-([0-9]{2})(T([0-9]{2}):([0-9]{2})(:([0-9]{2})(\.([0-9]+))?)?(Z|(([-+])([0-9]{2}):([0-9]{2})))?)?)?)?$/;

export function isISODate(str) {
	return re8601.test(str);
}

export function isoToDate(isoDate) {
	var d = isoDate.match(re8601);
	if (!d) return false;
	return new Date(isoDate);
}

export function isoToSQL(isoDate) {
	return dateToSQL(isoToDate(isoDate), true);
}

export function sqlToISO8601(sqlDate) {
	var date = sqlDate.substr(0, 10);
	var matches = date.match(/^([0-9]{4})\-([0-9]{2})\-([0-9]{2})/);
	if (!matches) {
		return false;
	}
	date = matches[1];
	if (matches[2] !== '00') {
		date += '-' + matches[2];
		if (matches[3] !== '00') {
			date += '-' + matches[3];
		}
	}
	var time = sqlDate.substr(11);
	if (time) {
		date += 'T' + time + 'Z';
	}
	return date;
}
